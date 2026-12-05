//! One-click installer: agent-browser binary + its Chrome, the game skill, Unsloth Studio registration.

use crate::ab;
use serde_json::{json, Value};
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};

/// Pinned for reliability; bump deliberately after testing.
const AGENT_BROWSER_VERSION: &str = "0.45.0";
pub const SKILL_NAME: &str = "graj-gry-turowe";
const SKILL_MD: &str = include_str!("../skills/graj-gry-turowe/SKILL.md");

pub fn run(yes: bool) {
    println!("==============================================");
    println!(" Graj z AI {} - instalator / installer", crate::VERSION);
    println!("==============================================\n");
    let ok = match steps(yes) {
        Ok(()) => {
            println!("\nGOTOWE! / DONE!");
            println!("W Unsloth: nowy czat -> wlacz narzedzia (Tools) i MCP 'graj' -> napisz np.:");
            println!("  \"@{SKILL_NAME} zagraj w kolko i krzyzyk na poki i wygraj\"");
            true
        }
        Err(e) => {
            println!("\nBLAD / ERROR: {e}");
            println!("Zrob zdjecie tego okna i wyslij Michalowi. / Send a screenshot of this window.");
            false
        }
    };
    if !yes {
        println!("\nNacisnij Enter, aby zamknac... / Press Enter to close...");
        let _ = std::io::stdin().lock().read_line(&mut String::new());
    }
    if !ok {
        std::process::exit(1);
    }
}

fn steps(yes: bool) -> Result<(), String> {
    let bin_dir = ab::data_dir().join("bin");
    std::fs::create_dir_all(&bin_dir).map_err(|e| format!("cannot create {}: {e}", bin_dir.display()))?;

    // 1. Copy myself to a stable place (the download folder may get cleaned).
    step(1, "Kopiuje program / Copying graj-mcp");
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let target = bin_dir.join(ab::exe_name("graj-mcp"));
    if !same_file(&me, &target) {
        let tmp = target.with_extension("new");
        std::fs::copy(&me, &tmp).map_err(|e| format!("copy failed: {e}"))?;
        replace(&tmp, &target)?;
    }
    make_executable(&target);
    done(&target.display().to_string());

    // 2. agent-browser native binary straight from the npm registry (no Node.js needed).
    step(2, &format!("Pobieram agent-browser {AGENT_BROWSER_VERSION} / Downloading agent-browser"));
    let ab_path = bin_dir.join(ab::exe_name("agent-browser"));
    install_agent_browser(&ab_path)?;
    done(&ab_path.display().to_string());

    // 3. Chrome for Testing for the AI (separate from the user's own Chrome).
    step(3, "Pobieram przegladarke dla AI (~150 MB) / Downloading the AI browser");
    let status = std::process::Command::new(&ab_path)
        .arg("install")
        .status()
        .map_err(|e| format!("agent-browser install failed to start: {e}"))?;
    if !status.success() {
        return Err("agent-browser install failed (no internet?)".into());
    }
    done("ok");

    // 4. The skill in the shared ~/.agents/skills (Unsloth Studio and most agents read it).
    step(4, &format!("Instaluje skill '{SKILL_NAME}' / Installing the skill"));
    let dir = ab::home_dir().join(".agents/skills").join(SKILL_NAME);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("SKILL.md"), SKILL_MD).map_err(|e| e.to_string())?;
    done(&dir.display().to_string());

    // 5. MCP config for any client + the apps the user picks.
    step(5, "Szukam programow AI / Looking for AI apps");
    let cfg = json!({"mcpServers": {"graj": {"command": target.to_string_lossy(), "args": ["mcp"]}}});
    let cfg_path = ab::data_dir().join("mcp.json");
    std::fs::write(&cfg_path, serde_json::to_string_pretty(&cfg).unwrap()).map_err(|e| e.to_string())?;
    let found = crate::harness::detect(&target);
    if found.is_empty() {
        println!("   ! Nie znalazlem programow AI / no AI apps found.");
        println!("   Uruchom Unsloth Studio i odpal instalator jeszcze raz, albo dodaj recznie:");
    } else {
        let labels: Vec<String> = found.iter().map(|t| format!("{}  ({})", t.name, t.detail)).collect();
        let picked: Vec<usize> = if yes {
            (0..found.len()).collect()
        } else {
            println!("   Spacja = zaznacz/odznacz, Enter = dalej / Space = toggle, Enter = continue");
            dialoguer::MultiSelect::new()
                .with_prompt("   Gdzie dodac 'graj'? / Where to add 'graj'?")
                .items(&labels)
                .defaults(&vec![true; labels.len()])
                .interact()
                .map_err(|e| format!("wybor przerwany / selection aborted: {e}"))?
        };
        for i in picked {
            let t = &found[i];
            match crate::harness::install(t, &target, &cfg, SKILL_MD) {
                Ok(msg) => done(&format!("{}: {msg}", t.name)),
                Err(e) => println!("   !  {}: {e}", t.name),
            }
        }
        println!("   Inne programy / other apps: wklej / paste:");
    }
    println!("{}", serde_json::to_string_pretty(&cfg).unwrap());
    println!("   (zapisane w / saved in {})", cfg_path.display());

    // 6. Smoke test: open a page in the AI browser and close it.
    step(6, "Test przegladarki / Browser test");
    std::env::set_var("GRAJ_AGENT_BROWSER", &ab_path);
    std::env::set_var("GRAJ_HEADLESS", "1");
    ab::run(&["open", "about:blank"])?;
    ab::run(&["close"]).ok();
    done("ok");
    Ok(())
}

fn step(n: u32, msg: &str) {
    println!("[{n}/6] {msg}...");
    let _ = std::io::stdout().flush();
}

fn done(msg: &str) {
    println!("   OK  {msg}");
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

fn replace(tmp: &Path, target: &Path) -> Result<(), String> {
    if target.exists() {
        // Windows cannot overwrite a running exe, but it can rename it out of the way.
        let old = target.with_extension("old");
        let _ = std::fs::remove_file(&old);
        let _ = std::fs::rename(target, &old);
    }
    std::fs::rename(tmp, target).map_err(|e| format!("cannot place {}: {e}", target.display()))
}

#[cfg(unix)]
fn make_executable(p: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755));
}
#[cfg(not(unix))]
fn make_executable(_: &Path) {}

fn npm_platform() -> Result<&'static str, String> {
    let p = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "win32-x64-msvc",
        ("macos", "aarch64") => "darwin-arm64",
        ("macos", "x86_64") => "darwin-x64",
        ("linux", "x86_64") => "linux-x64-gnu",
        ("linux", "aarch64") => "linux-arm64-gnu",
        (os, arch) => return Err(format!("unsupported system {os}/{arch}")),
    };
    Ok(p)
}

fn install_agent_browser(dest: &Path) -> Result<(), String> {
    if dest.exists() {
        if let Ok(out) = std::process::Command::new(dest).arg("--version").output() {
            if String::from_utf8_lossy(&out.stdout).contains(AGENT_BROWSER_VERSION) {
                return Ok(());
            }
        }
    }
    let pkg = format!("@agent-browser/cli-{}", npm_platform()?);
    let meta: Value = ureq::get(&format!("https://registry.npmjs.org/{pkg}/{AGENT_BROWSER_VERSION}"))
        .call()
        .map_err(|e| format!("npm registry: {e}"))?
        .into_json()
        .map_err(|e| e.to_string())?;
    let url = meta["dist"]["tarball"].as_str().ok_or("no tarball in npm metadata")?;
    let mut bytes = Vec::new();
    ureq::get(url)
        .call()
        .map_err(|e| format!("download: {e}"))?
        .into_reader()
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let want = ab::exe_name("agent-browser");
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(&bytes[..]));
    let tmp = dest.with_extension("new");
    for entry in archive.entries().map_err(|e| e.to_string())? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        let path: PathBuf = entry.path().map_err(|e| e.to_string())?.into_owned();
        if path.file_name().map(|n| n.to_string_lossy() == want).unwrap_or(false) {
            entry.unpack(&tmp).map_err(|e| e.to_string())?;
            make_executable(&tmp);
            return replace(&tmp, dest);
        }
    }
    Err(format!("{want} not found in {pkg}"))
}

fn studio_home() -> PathBuf {
    std::env::var("UNSLOTH_STUDIO_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| ab::home_dir().join(".unsloth").join("studio"))
}

pub fn find_unsloth() -> Option<String> {
    for port in [8888, 8889, 8890, 8891, 8892] {
        let base = format!("http://127.0.0.1:{port}");
        if let Ok(r) = ureq::get(&format!("{base}/api/health")).timeout(std::time::Duration::from_secs(2)).call() {
            if r.into_string().map(|s| s.contains("Unsloth")).unwrap_or(false) {
                return Some(base);
            }
        }
    }
    None
}

fn token(base: &str) -> Result<String, String> {
    // Unsloth Desktop keeps a local secret readable only by this user; use it when present.
    let secret_file = studio_home().join("auth").join(".desktop_secret");
    if let Ok(secret) = std::fs::read_to_string(&secret_file) {
        if let Ok(r) = ureq::post(&format!("{base}/api/auth/desktop-login")).send_json(json!({"secret": secret.trim()})) {
            if let Ok(v) = r.into_json::<Value>() {
                if let Some(t) = v["access_token"].as_str() {
                    return Ok(t.to_string());
                }
            }
        }
    }
    // Fall back to asking for the Unsloth login (only when someone can answer).
    if !std::io::IsTerminal::is_terminal(&std::io::stdin()) || std::env::var("GRAJ_NONINTERACTIVE").is_ok() {
        return Err("no Unsloth Desktop secret here; run the installer in a terminal to log in, or import mcp.json in Unsloth".into());
    }
    print!("   Unsloth login (Enter = unsloth): ");
    let _ = std::io::stdout().flush();
    let mut user = String::new();
    std::io::stdin().lock().read_line(&mut user).map_err(|e| e.to_string())?;
    let user = if user.trim().is_empty() { "unsloth".to_string() } else { user.trim().to_string() };
    print!("   Haslo do Unsloth / Unsloth password: ");
    let _ = std::io::stdout().flush();
    let mut pass = String::new();
    std::io::stdin().lock().read_line(&mut pass).map_err(|e| e.to_string())?;
    let r = ureq::post(&format!("{base}/api/auth/login"))
        .send_json(json!({"username": user, "password": pass.trim_end_matches(['\r', '\n'])}))
        .map_err(|_| "wrong Unsloth login or password".to_string())?;
    let v: Value = r.into_json().map_err(|e| e.to_string())?;
    v["access_token"].as_str().map(String::from).ok_or_else(|| "Unsloth login failed".into())
}

pub fn register_unsloth(cfg: &Value) -> Result<String, String> {
    let base = find_unsloth().ok_or("Unsloth Studio is not running")?;
    let tok = token(&base)?;
    let r = ureq::post(&format!("{base}/api/mcp/servers/import"))
        .set("Authorization", &format!("Bearer {tok}"))
        .send_json(json!({"config": cfg}))
        .map_err(|e| match e {
            ureq::Error::Status(code, resp) => format!("Unsloth refused ({code}): {}", resp.into_string().unwrap_or_default()),
            other => other.to_string(),
        })?;
    let v: Value = r.into_json().map_err(|e| e.to_string())?;
    let created = v["created"].as_array().map(|a| a.len()).unwrap_or(0);
    let skipped = v["skipped"].as_array().map(|a| a.len()).unwrap_or(0);
    if let Some(errs) = v["errors"].as_array().filter(|a| !a.is_empty()) {
        return Err(format!("Unsloth: {}", errs.iter().filter_map(|e| e.as_str()).collect::<Vec<_>>().join("; ")));
    }
    Ok(match (created, skipped) {
        (c, _) if c > 0 => format!("dodano MCP 'graj' w Unsloth ({base})"),
        (_, s) if s > 0 => "MCP 'graj' juz byl w Unsloth / already registered".into(),
        _ => "Unsloth: nic do zrobienia".into(),
    })
}
