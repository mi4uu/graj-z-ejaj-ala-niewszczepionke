//! Game-friendly browser tools built on agent-browser.
//!
//! Design rules (they exist because small local models get lost easily):
//! - few tools, plain arguments, no CSS selectors or refs to manage;
//! - the page never scrolls: the game area is put in view once and screenshots are
//!   cropped to it, so the model never "loses" the board;
//! - every action returns a fresh numbered screenshot, so the model always sees the result.

use crate::ab;
use base64::Engine;
use serde_json::{json, Value};
use std::time::Duration;

/// JS that finds the game area (known selectors first, else the largest visible iframe/canvas),
/// tags it with data-graj-game and returns its viewport rectangle.
const FIND_GAME_JS: &str = r#"(() => {
  const vis = e => { const r = e.getBoundingClientRect(); return r.width > 250 && r.height > 180 ? r : null; };
  let el = null;
  for (const s of ['#game-element', 'iframe#game', '#game iframe', 'iframe[title*="game" i]', '#gameContainer canvas', 'canvas#canvas']) {
    const e = document.querySelector(s); if (e && vis(e)) { el = e; break; }
  }
  if (!el) {
    let best = 0;
    for (const e of document.querySelectorAll('iframe, canvas')) {
      const r = vis(e); if (r && r.width * r.height > best) { best = r.width * r.height; el = e; }
    }
    if (best < 120000) el = null;
  }
  document.querySelectorAll('[data-graj-game]').forEach(e => e.removeAttribute('data-graj-game'));
  if (!el) return JSON.stringify(null);
  el.setAttribute('data-graj-game', '1');
  const r = el.getBoundingClientRect();
  return JSON.stringify({x: r.x, y: r.y, w: r.width, h: r.height, vw: innerWidth, vh: innerHeight});
})()"#;

const GAME_SEL: &str = "[data-graj-game='1']";

const CONSENT_WORDS: &[&str] = &[
    "agree", "accept all", "accept", "i agree", "allow all", "consent", "got it",
    "akceptuj", "zaakceptuj", "zgadzam", "zgoda", "przejdź do serwisu",
];

const INTERACTIVE: &[&str] = &[
    "button", "link", "checkbox", "radio", "textbox", "searchbox", "combobox", "tab", "menuitem",
    "option", "switch", "slider", "gridcell", "cell",
];

pub struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

pub struct Mark {
    number: u64,
    role: String,
    name: String,
    // box in screenshot (CSS) pixels
    bx: f64,
    by: f64,
    bw: f64,
    bh: f64,
}

pub struct View {
    rect: Option<Rect>,
    marks: Vec<Mark>,
    png: Vec<u8>,
    img_w: f64,
}

pub fn list() -> Value {
    json!([
        {
            "name": "start_game",
            "description": "Find a game on poki.com by name (or open a game URL) and load it ready to play. Returns the game rules/description and a numbered screenshot of the game. Use this first.",
            "inputSchema": {"type": "object", "properties": {
                "game": {"type": "string", "description": "Game name, e.g. 'tic tac toe', or a full URL"}
            }, "required": ["game"]}
        },
        {
            "name": "find_games",
            "description": "Search poki.com and list matching games (name and URL).",
            "inputSchema": {"type": "object", "properties": {
                "query": {"type": "string", "description": "What to search for, e.g. 'chess'"}
            }, "required": ["query"]}
        },
        {
            "name": "look",
            "description": "Screenshot of the game (or page) with red numbered boxes on everything clickable, plus the list of those numbers. Call it whenever you are unsure what is on screen.",
            "inputSchema": {"type": "object", "properties": {}}
        },
        {
            "name": "click",
            "description": "Click something in the game. target = the red number from the screenshot (e.g. '769'), or its label (e.g. '2-2', 'Play'), or 'x,y' pixel position in the screenshot. Returns a new screenshot after the click.",
            "inputSchema": {"type": "object", "properties": {
                "target": {"type": "string", "description": "Number, label or 'x,y'"}
            }, "required": ["target"]}
        },
        {
            "name": "wait",
            "description": "Wait (for the opponent's move, an animation or an ad), then return a new screenshot.",
            "inputSchema": {"type": "object", "properties": {
                "seconds": {"type": "number", "description": "1 to 30, default 2"}
            }}
        },
        {
            "name": "press_key",
            "description": "Press a keyboard key, e.g. Enter, Space, ArrowUp, Escape. Returns a new screenshot.",
            "inputSchema": {"type": "object", "properties": {
                "key": {"type": "string"}
            }, "required": ["key"]}
        },
        {
            "name": "type_text",
            "description": "Type text at the current focus (click the text field first). Returns a new screenshot.",
            "inputSchema": {"type": "object", "properties": {
                "text": {"type": "string"}
            }, "required": ["text"]}
        },
        {
            "name": "read_page",
            "description": "Read the text of the current page (game description, rules, instructions).",
            "inputSchema": {"type": "object", "properties": {}}
        },
        {
            "name": "open_page",
            "description": "Open any web page URL.",
            "inputSchema": {"type": "object", "properties": {
                "url": {"type": "string"}
            }, "required": ["url"]}
        }
    ])
}

pub fn call(name: &str, args: &Value) -> Result<Vec<Value>, String> {
    let s = |k: &str| args.get(k).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    match name {
        "start_game" => start_game(&s("game")),
        "find_games" => find_games(&s("query")).map(|t| vec![text(t)]),
        "look" => look_content("Current screen."),
        "click" => click(&s("target")),
        "wait" => {
            let secs = args.get("seconds").and_then(|v| v.as_f64()).unwrap_or(2.0).clamp(0.5, 30.0);
            std::thread::sleep(Duration::from_millis((secs * 1000.0) as u64));
            look_content(&format!("Waited {secs} s."))
        }
        "press_key" => {
            ab::run(&["press", &s("key")])?;
            settle();
            look_content(&format!("Pressed {}.", s("key")))
        }
        "type_text" => {
            ab::run(&["keyboard", "type", &s("text")])?;
            settle();
            look_content("Typed the text.")
        }
        "read_page" => read_page().map(|t| vec![text(t)]),
        "open_page" => {
            let url = s("url");
            open(&url)?;
            look_content(&format!("Opened {url}."))
        }
        _ => Err(format!("unknown tool {name}")),
    }
}

fn text(t: impl Into<String>) -> Value {
    json!({"type": "text", "text": t.into()})
}

fn settle() {
    std::thread::sleep(Duration::from_millis(1300));
}

fn open(url: &str) -> Result<(), String> {
    let url = if url.contains("://") || url == "about:blank" {
        url.to_string()
    } else {
        format!("https://{url}")
    };
    ab::run(&["set", "viewport", "1280", "800"]).ok();
    ab::run(&["open", &url])?;
    ab::run(&["wait", "--load", "domcontentloaded"]).ok();
    std::thread::sleep(Duration::from_millis(1500));
    dismiss_consent();
    Ok(())
}

/// Click a cookie/consent button if one is showing. Best effort, never fails.
fn dismiss_consent() {
    for _ in 0..2 {
        let Ok(snap) = ab::run(&["snapshot", "-i", "-c"]) else { return };
        let Some(refs) = snap.get("refs").and_then(|r| r.as_object()) else { return };
        let mut hit = None;
        'outer: for word in CONSENT_WORDS {
            for (r, info) in refs {
                let role = info["role"].as_str().unwrap_or("");
                let name = info["name"].as_str().unwrap_or("").trim().to_lowercase();
                if role == "button" && (name == *word || (word.len() > 5 && name.starts_with(word))) {
                    hit = Some(format!("@{r}"));
                    break 'outer;
                }
            }
        }
        match hit {
            Some(r) => {
                ab::run(&["click", &r]).ok();
                std::thread::sleep(Duration::from_millis(800));
            }
            None => return,
        }
    }
}

struct Game {
    name: String,
    url: String,
}

fn search_poki(query: &str) -> Result<Vec<Game>, String> {
    let q: String = query
        .chars()
        .map(|c| if c.is_alphanumeric() { c.to_string() } else { "+".into() })
        .collect();
    open(&format!("https://poki.com/en?search={q}"))?;
    std::thread::sleep(Duration::from_millis(1500));
    let js = r#"(() => {
      const root = document.querySelector('search, [role=search]') || document;
      const out = []; const seen = new Set();
      for (const a of root.querySelectorAll('a[href*="/g/"]')) {
        const href = new URL(a.getAttribute('href'), location.href).href;
        if (seen.has(href)) continue; seen.add(href);
        const img = a.querySelector('img');
        const name = (a.getAttribute('aria-label') || (img && img.alt) || a.textContent || '').trim().replace(/\s+/g, ' ');
        out.push({name, url: href});
        if (out.length >= 15) break;
      }
      return JSON.stringify(out);
    })()"#;
    let v = ab::eval(js)?;
    let arr: Vec<Value> = serde_json::from_str(v.as_str().unwrap_or("[]")).unwrap_or_default();
    Ok(arr
        .into_iter()
        .map(|g| Game {
            name: dedupe_name(g["name"].as_str().unwrap_or("")),
            url: g["url"].as_str().unwrap_or("").to_string(),
        })
        .filter(|g| !g.url.is_empty())
        .collect())
}

/// Poki repeats the title ("Chess Pro Chess Pro"); keep one copy.
fn dedupe_name(n: &str) -> String {
    let words: Vec<&str> = n.split_whitespace().collect();
    let half = words.len() / 2;
    if words.len() % 2 == 0 && half > 0 && words[..half] == words[half..] {
        words[..half].join(" ")
    } else {
        words.join(" ")
    }
}

fn find_games(query: &str) -> Result<String, String> {
    let games = search_poki(query)?;
    if games.is_empty() {
        return Ok(format!("No games found for '{query}'. Try a shorter or English name."));
    }
    let mut out = format!("Games for '{query}':\n");
    for g in games {
        out.push_str(&format!("- {} -> {}\n", g.name, g.url));
    }
    out.push_str("Next: call start_game with the name or URL.");
    Ok(out)
}

fn score(name: &str, query: &str) -> i32 {
    let n = name.to_lowercase();
    let q = query.to_lowercase();
    if n == q {
        return 100;
    }
    let mut s = 0;
    if n.contains(&q) {
        s += 50;
    }
    for w in q.split_whitespace() {
        if n.contains(w) {
            s += 10;
        }
    }
    s
}

fn start_game(game: &str) -> Result<Vec<Value>, String> {
    if game.is_empty() {
        return Err("give the game name, e.g. 'tic tac toe'".into());
    }
    let (name, url) = if game.contains("://") || game.starts_with("poki.com") {
        (String::new(), game.to_string())
    } else {
        let games = search_poki(game)?;
        let best = games
            .into_iter()
            .enumerate()
            .max_by_key(|(i, g)| score(&g.name, game) * 100 - *i as i32)
            .map(|(_, g)| g)
            .ok_or_else(|| format!("no game called '{game}' on poki.com"))?;
        (best.name, best.url)
    };
    open(&url)?;
    // Wait for the game frame to appear (Poki shows it after a short loader / ad).
    let mut found = false;
    for _ in 0..20 {
        if game_rect().is_some() {
            found = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(700));
    }
    if found {
        ab::run(&["scrollintoview", GAME_SEL]).ok();
        ab::eval("window.scrollBy(0, -8)").ok();
        std::thread::sleep(Duration::from_millis(2500));
    }
    let title = ab::run(&["get", "title"]).ok().and_then(|v| v["title"].as_str().map(String::from));
    let desc = description(name.as_str());
    let mut head = format!(
        "Game loaded: {}\nURL: {url}\n",
        if name.is_empty() { title.unwrap_or_default() } else { name }
    );
    if !desc.is_empty() {
        head.push_str(&format!("\nAbout the game (from the page):\n{desc}\n"));
    }
    if !found {
        head.push_str("\nI could not find the game area yet (maybe an ad or loader). Call wait, then look.\n");
    }
    look_content(&head)
}

fn description(name: &str) -> String {
    let Ok(t) = read_text() else { return String::new() };
    // Poki: the description is a markdown section "# <Game name>" ... up to "## More games like".
    let key = name.to_lowercase();
    let mut start = None;
    let mut pos = 0;
    for line in t.split_inclusive('\n') {
        let l = line.trim().to_lowercase();
        if l.starts_with("# ") && (key.is_empty() || l.contains(&key)) {
            start = Some(pos);
            break;
        }
        pos += line.len();
    }
    let Some(i) = start else { return String::new() };
    let body = &t[i..];
    let end = body.find("\n## More games").unwrap_or(body.len());
    trim_chars(body[..end].trim(), 2000)
}

fn read_text() -> Result<String, String> {
    let v = ab::run(&["read"])?;
    Ok(v["content"].as_str().unwrap_or("").to_string())
}

fn read_page() -> Result<String, String> {
    let t = read_text()?;
    Ok(trim_chars(&t, 6000))
}

fn trim_chars(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let cut: String = s.chars().take(n).collect();
        format!("{cut}\n[...]")
    }
}

fn game_rect() -> Option<Rect> {
    let v = ab::eval(FIND_GAME_JS).ok()?;
    let r: Value = serde_json::from_str(v.as_str()?).ok()?;
    if r.is_null() {
        return None;
    }
    Some(Rect {
        x: r["x"].as_f64()?,
        y: r["y"].as_f64()?,
        w: r["w"].as_f64()?,
        h: r["h"].as_f64()?,
    })
}

fn capture() -> Result<View, String> {
    let rect = game_rect();
    // A game partly outside the window: bring it back once (the model never scrolls itself).
    if let Some(r) = &rect {
        let vh = ab::eval("innerHeight").ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
        if r.y < -2.0 || r.y + r.h > vh + 2.0 {
            ab::run(&["scrollintoview", GAME_SEL]).ok();
        }
    }
    let rect = if rect.is_some() { game_rect() } else { None };
    let path = std::env::temp_dir().join(format!("graj-{}.png", std::process::id()));
    let p = path.to_string_lossy().to_string();
    let data = match rect {
        Some(_) => ab::run(&["screenshot", GAME_SEL, &p, "--annotate"])?,
        None => ab::run(&["screenshot", &p, "--annotate"])?,
    };
    let png = std::fs::read(&path).map_err(|e| format!("screenshot missing: {e}"))?;
    let _ = std::fs::remove_file(&path);
    let img_w = png_width(&png).unwrap_or(0.0);
    let mut marks = Vec::new();
    if let Some(list) = data["annotations"].as_array() {
        for a in list {
            let role = a["role"].as_str().unwrap_or("").to_string();
            if !INTERACTIVE.contains(&role.as_str()) {
                continue;
            }
            let b = &a["box"];
            marks.push(Mark {
                number: a["number"].as_u64().unwrap_or(0),
                role,
                name: a["name"].as_str().unwrap_or("").trim().to_string(),
                bx: b["x"].as_f64().unwrap_or(0.0),
                by: b["y"].as_f64().unwrap_or(0.0),
                bw: b["width"].as_f64().unwrap_or(0.0),
                bh: b["height"].as_f64().unwrap_or(0.0),
            });
        }
    }
    Ok(View { rect, marks, png, img_w })
}

fn png_width(png: &[u8]) -> Option<f64> {
    if png.len() < 24 || &png[1..4] != b"PNG" {
        return None;
    }
    Some(u32::from_be_bytes([png[16], png[17], png[18], png[19]]) as f64)
}

fn look_content(header: &str) -> Result<Vec<Value>, String> {
    let v = capture()?;
    let mut t = String::from(header.trim_end());
    t.push_str("\n\n");
    if v.rect.is_some() {
        t.push_str("The screenshot shows only the game area. ");
    } else {
        t.push_str("The screenshot shows the browser window. ");
    }
    if v.marks.is_empty() {
        t.push_str("No numbered items; click by 'x,y' position in the screenshot if needed.");
    } else {
        t.push_str("Clickable items (red number: label):\n");
        for m in v.marks.iter().take(80) {
            let label = if m.name.is_empty() { "(no label)".to_string() } else { m.name.clone() };
            t.push_str(&format!("[{}] {} {}\n", m.number, m.role, label));
        }
        t.push_str("To act: click with the number, e.g. click target='");
        t.push_str(&v.marks[0].number.to_string());
        t.push_str("'.");
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(&v.png);
    Ok(vec![text(t), json!({"type": "image", "data": b64, "mimeType": "image/png"})])
}

fn click(target: &str) -> Result<Vec<Value>, String> {
    if target.is_empty() {
        return Err("target is empty: give the red number from the screenshot".into());
    }
    let v = capture()?;
    let (ox, oy, rw) = match &v.rect {
        Some(r) => (r.x, r.y, r.w),
        None => (0.0, 0.0, 0.0),
    };
    // screenshot pixels -> CSS pixels (device pixel ratio may be > 1)
    let scale = if rw > 0.0 && v.img_w > 0.0 { v.img_w / rw } else { 1.0 };
    let t = target.trim().trim_start_matches('[').trim_end_matches(']').trim_start_matches('@').trim_start_matches('e');
    let (x, y, what) = if let Some((a, b)) = t.split_once(',') {
        let (a, b) = (a.trim().parse::<f64>(), b.trim().parse::<f64>());
        match (a, b) {
            (Ok(a), Ok(b)) => (ox + a / scale, oy + b / scale, format!("position {a},{b}")),
            _ => return Err(format!("could not read '{target}' as x,y")),
        }
    } else {
        let m = find_mark(&v.marks, target, t).ok_or_else(|| {
            format!("nothing called '{target}' on screen. Call look and use one of the red numbers.")
        })?;
        let label = if m.name.is_empty() { m.role.clone() } else { m.name.clone() };
        (ox + m.bx + m.bw / 2.0, oy + m.by + m.bh / 2.0, format!("[{}] {}", m.number, label))
    };
    let (xs, ys) = (format!("{x:.1}"), format!("{y:.1}"));
    ab::run(&["mouse", "move", &xs, &ys])?;
    ab::run(&["mouse", "down", "left"])?;
    ab::run(&["mouse", "up", "left"])?;
    settle();
    look_content(&format!("Clicked {what}."))
}

fn find_mark<'a>(marks: &'a [Mark], raw: &str, t: &str) -> Option<&'a Mark> {
    if let Ok(n) = t.parse::<u64>() {
        if let Some(m) = marks.iter().find(|m| m.number == n) {
            return Some(m);
        }
    }
    let q = raw.trim().to_lowercase();
    marks
        .iter()
        .find(|m| m.name.to_lowercase() == q)
        .or_else(|| marks.iter().find(|m| m.name.to_lowercase().contains(&q)))
}
