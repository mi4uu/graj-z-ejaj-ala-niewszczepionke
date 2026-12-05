//! graj-mcp: one-click MCP server that lets a local LLM open and play turn-based browser games.
//!
//! `graj-mcp`          double-clicked (a terminal is attached): runs the installer
//! `graj-mcp install`  installer: agent-browser + its Chrome, the skill, Unsloth Studio registration
//! `graj-mcp mcp`      MCP stdio server (what Unsloth / LM Studio / Claude Desktop start)
//! `graj-mcp call <tool> [json]`  run one tool from a terminal (debugging)

mod ab;
mod grid;
mod harness;
mod install;
mod tools;

use serde_json::{json, Value};
use std::io::{BufRead, IsTerminal, Write};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("mcp") => serve(),
        Some("install") => {
            let yes = args.iter().any(|a| a == "--yes");
            if yes {
                std::env::set_var("GRAJ_NONINTERACTIVE", "1");
            }
            install::run(yes)
        }
        Some("call") => {
            let name = args.get(1).cloned().unwrap_or_default();
            let a: Value = args.get(2).and_then(|s| serde_json::from_str(s).ok()).unwrap_or(json!({}));
            match tools::call(&name, &a) {
                Ok(content) => {
                    for c in content {
                        if c["type"] == "text" {
                            println!("{}", c["text"].as_str().unwrap_or(""));
                        } else {
                            println!("[image {} bytes base64]", c["data"].as_str().map(str::len).unwrap_or(0));
                        }
                    }
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("detect") => {
            let exe = ab::data_dir().join("bin").join(ab::exe_name("graj-mcp"));
            for t in harness::detect(&exe) {
                println!("{:<22} {}", t.name, t.detail);
            }
        }
        Some("--version") | Some("-V") => println!("graj-mcp {VERSION}"),
        Some("--help") | Some("-h") => println!(
            "graj-mcp {VERSION}\n\nUsage:\n  graj-mcp install [--yes]   set everything up\n  graj-mcp detect            list AI apps found on this computer\n  graj-mcp mcp               MCP stdio server\n  graj-mcp call <tool> [json] run one tool"
        ),
        None if std::io::stdin().is_terminal() => install::run(false),
        None => serve(),
        Some(other) => {
            eprintln!("unknown command '{other}', see --help");
            std::process::exit(2);
        }
    }
}

/// Minimal MCP server over stdio (newline-delimited JSON-RPC 2.0).
fn serve() {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let Ok(req) = serde_json::from_str::<Value>(&line) else { continue };
        let Some(id) = req.get("id").cloned() else { continue }; // notification
        let method = req["method"].as_str().unwrap_or("");
        let resp = match method {
            "initialize" => {
                let pv = req["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18");
                ok(&id, json!({
                    "protocolVersion": pv,
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": "graj", "title": "Graj z AI (browser games)", "version": VERSION},
                    "instructions": "Browser tools for playing turn-based web games. Start with start_game. Every action returns a screenshot of the game with red numbers; click by number. Never guess: call look when unsure. Wait after your move so the opponent can play."
                }))
            }
            "ping" => ok(&id, json!({})),
            "tools/list" => ok(&id, json!({"tools": tools::list()})),
            "tools/call" => {
                let name = req["params"]["name"].as_str().unwrap_or("");
                let args = req["params"].get("arguments").cloned().unwrap_or(json!({}));
                match tools::call(name, &args) {
                    Ok(content) => ok(&id, json!({"content": content, "isError": false})),
                    Err(e) => ok(&id, json!({"content": [{"type": "text", "text": format!("Error: {e}")}], "isError": true})),
                }
            }
            "resources/list" => ok(&id, json!({"resources": []})),
            "prompts/list" => ok(&id, json!({"prompts": []})),
            _ => json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": format!("method not found: {method}")}}),
        };
        let _ = writeln!(out, "{resp}");
        let _ = out.flush();
    }
}

fn ok(id: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}
