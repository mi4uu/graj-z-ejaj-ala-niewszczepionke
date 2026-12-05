//! Find AI apps / coding harnesses on this computer and add the graj MCP server (and skill) to the
//! ones the user ticks. Coding agents go through the `agent-config` crate (26 harnesses, atomic
//! writes, backups, ownership ledger); Unsloth Studio, LM Studio and Claude Desktop are handled here.

use crate::ab;
use agent_config::{McpSpec, PlannedChange, Scope, SkillSpec};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub const OWNER: &str = "graj-z-ai";
const SERVER: &str = "graj";

#[derive(Clone)]
pub enum Kind {
    Unsloth,
    JsonFile(PathBuf),
    Agent(&'static str),
}

#[derive(Clone)]
pub struct Target {
    pub name: String,
    pub kind: Kind,
    pub detail: String,
}

/// Everything installed on this computer that can take an MCP server.
pub fn detect(exe: &Path) -> Vec<Target> {
    let mut out = Vec::new();
    if let Some(base) = crate::install::find_unsloth() {
        out.push(Target { name: "Unsloth Studio".into(), kind: Kind::Unsloth, detail: base });
    }
    if let Some(p) = lm_studio_config() {
        out.push(Target { name: "LM Studio".into(), detail: p.display().to_string(), kind: Kind::JsonFile(p) });
    }
    if let Some(p) = claude_desktop_config() {
        out.push(Target { name: "Claude Desktop".into(), detail: p.display().to_string(), kind: Kind::JsonFile(p) });
    }
    let spec = match mcp_spec(exe) {
        Ok(s) => s,
        Err(_) => return out,
    };
    let names: Vec<(&'static str, &'static str)> =
        agent_config::all().iter().map(|i| (i.id(), i.display_name())).collect();
    for surface in agent_config::mcp_capable() {
        let id = surface.id();
        if !surface.supported_mcp_scopes().contains(&Scope::Global.kind()) {
            continue;
        }
        let Ok(plan) = surface.plan_install_mcp(&Scope::Global, &spec) else { continue };
        let Some((path, existing)) = plan.changes.iter().find_map(|c| match c {
            PlannedChange::PatchFile { path } => Some((path.clone(), true)),
            PlannedChange::CreateFile { path } => Some((path.clone(), false)),
            _ => None,
        }) else {
            continue;
        };
        // Installed = its config file exists, or its own folder exists (the planner would not
        // need to create any directory). A planned CreateDir means the app is not there.
        let needs_dir = plan.changes.iter().any(|c| matches!(c, PlannedChange::CreateDir { .. }));
        if existing || (!needs_dir && app_dir_exists(&path)) {
            let name = names.iter().find(|(i, _)| *i == id).map(|(_, n)| n.to_string()).unwrap_or(id.to_string());
            out.push(Target { name, kind: Kind::Agent(id), detail: path.display().to_string() });
        }
    }
    out
}

/// The app owns a folder somewhere between the config file and the home / generic config dirs.
fn app_dir_exists(path: &Path) -> bool {
    let home = ab::home_dir();
    let generic: Vec<PathBuf> = [
        home.clone(),
        home.join(".config"),
        home.join("Library"),
        home.join("Library/Application Support"),
        home.join("AppData"),
        home.join("AppData/Roaming"),
        home.join("AppData/Local"),
    ]
    .into_iter()
    .chain(std::env::var("APPDATA").ok().map(PathBuf::from))
    .chain(std::env::var("LOCALAPPDATA").ok().map(PathBuf::from))
    .collect();
    let mut dir = path.parent();
    while let Some(d) = dir {
        if generic.iter().any(|g| g == d) || !d.starts_with(&home) {
            return false;
        }
        if d.is_dir() {
            return true;
        }
        dir = d.parent();
    }
    false
}

fn lm_studio_config() -> Option<PathBuf> {
    let dir = ab::home_dir().join(".lmstudio");
    dir.is_dir().then(|| dir.join("mcp.json"))
}

fn claude_desktop_config() -> Option<PathBuf> {
    let dir = if cfg!(windows) {
        PathBuf::from(std::env::var("APPDATA").ok()?).join("Claude")
    } else if cfg!(target_os = "macos") {
        ab::home_dir().join("Library/Application Support/Claude")
    } else {
        ab::home_dir().join(".config/Claude")
    };
    dir.is_dir().then(|| dir.join("claude_desktop_config.json"))
}

fn mcp_spec(exe: &Path) -> Result<McpSpec, String> {
    McpSpec::builder(SERVER)
        .owner(OWNER)
        .stdio(exe.to_string_lossy().to_string(), ["mcp"])
        .try_build()
        .map_err(|e| e.to_string())
}

/// Install into one target. Returns a short status line.
pub fn install(t: &Target, exe: &Path, cfg: &Value, skill_md: &str) -> Result<String, String> {
    match &t.kind {
        Kind::Unsloth => crate::install::register_unsloth(cfg),
        Kind::JsonFile(p) => merge_json(p, exe).map(|_| format!("MCP 'graj' w {}", p.display())),
        Kind::Agent(id) => {
            let spec = mcp_spec(exe)?;
            let surface = agent_config::mcp_by_id(id).ok_or("unknown harness")?;
            let _ = surface.install_mcp(&Scope::Global, &spec).map_err(|e| e.to_string())?;
            let mut msg = "MCP 'graj'".to_string();
            if let Some(sk) = agent_config::skill_by_id(id) {
                match skill_spec(skill_md).and_then(|s| sk.install_skill(&Scope::Global, &s).map_err(|e| e.to_string())) {
                    Ok(_) => msg.push_str(" + skill"),
                    Err(e) => msg.push_str(&format!(" (skill pominiety: {e})")),
                }
            }
            Ok(msg)
        }
    }
}

fn skill_spec(skill_md: &str) -> Result<SkillSpec, String> {
    // Split the YAML front matter off: agent-config writes its own.
    let (desc, body) = match skill_md.strip_prefix("---") {
        Some(rest) => {
            let end = rest.find("\n---").unwrap_or(0);
            let front = &rest[..end];
            let desc = front
                .lines()
                .find_map(|l| l.strip_prefix("description:"))
                .unwrap_or("Play browser games with the graj tools.")
                .trim()
                .to_string();
            (desc, rest[end + 4..].trim_start().to_string())
        }
        None => ("Play browser games with the graj tools.".to_string(), skill_md.to_string()),
    };
    SkillSpec::builder(crate::install::SKILL_NAME)
        .owner(OWNER)
        .description(desc)
        .body(body)
        .try_build()
        .map_err(|e| e.to_string())
}

/// Add mcpServers.graj to a Claude-Desktop-style JSON file, keeping everything else.
fn merge_json(path: &Path, exe: &Path) -> Result<(), String> {
    let mut root: Value = match std::fs::read_to_string(path) {
        Ok(s) if !s.trim().is_empty() => serde_json::from_str(&s).map_err(|e| format!("{}: {e}", path.display()))?,
        _ => json!({}),
    };
    if path.exists() {
        let bak = path.with_extension("json.bak");
        if !bak.exists() {
            std::fs::copy(path, &bak).map_err(|e| e.to_string())?;
        }
    }
    let obj = root.as_object_mut().ok_or("config is not a JSON object")?;
    let servers = obj.entry("mcpServers").or_insert_with(|| json!({}));
    let servers = servers.as_object_mut().ok_or("mcpServers is not an object")?;
    servers.insert(SERVER.into(), json!({"command": exe.to_string_lossy(), "args": ["mcp"]}));
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&root).unwrap()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}
