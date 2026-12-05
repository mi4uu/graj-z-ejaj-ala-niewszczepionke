//! Thin wrapper around the agent-browser CLI (`--json` mode).

use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;

pub const SESSION: &str = "graj";

pub fn exe_name(base: &str) -> String {
    if cfg!(windows) {
        format!("{base}.exe")
    } else {
        base.to_string()
    }
}

/// Where graj-z-ai keeps its binaries and settings.
pub fn data_dir() -> PathBuf {
    if let Ok(p) = std::env::var("GRAJ_HOME") {
        return PathBuf::from(p);
    }
    if cfg!(windows) {
        let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
        PathBuf::from(base).join("graj-z-ai")
    } else if cfg!(target_os = "macos") {
        home_dir().join("Library/Application Support/graj-z-ai")
    } else {
        let base = std::env::var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| home_dir().join(".local/share"));
        base.join("graj-z-ai")
    }
}

pub fn home_dir() -> PathBuf {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var(var).map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("."))
}

/// agent-browser binary: $GRAJ_AGENT_BROWSER, next to this exe, then the data dir.
pub fn binary() -> PathBuf {
    if let Ok(p) = std::env::var("GRAJ_AGENT_BROWSER") {
        return PathBuf::from(p);
    }
    let name = exe_name("agent-browser");
    if let Ok(me) = std::env::current_exe() {
        if let Some(dir) = me.parent() {
            let cand = dir.join(&name);
            if cand.exists() {
                return cand;
            }
        }
    }
    data_dir().join("bin").join(name)
}

/// Run `agent-browser --json <args>` and return its `data` field.
pub fn run(args: &[&str]) -> Result<Value, String> {
    let mut cmd = Command::new(binary());
    cmd.arg("--json");
    if std::env::var("GRAJ_CHROME").map(|v| v == "own").unwrap_or(false) {
        cmd.arg("--auto-connect");
    }
    cmd.args(args);
    cmd.env("AGENT_BROWSER_SESSION", SESSION);
    if std::env::var("GRAJ_HEADLESS").map(|v| v != "1").unwrap_or(true) {
        cmd.env("AGENT_BROWSER_HEADED", "1");
    }
    cmd.stdin(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let out = cmd
        .output()
        .map_err(|e| format!("cannot start agent-browser ({}): {e}", binary().display()))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout.lines().rev().find(|l| l.trim_start().starts_with('{'));
    let Some(line) = line else {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("agent-browser gave no answer: {}", err.trim()));
    };
    let v: Value = serde_json::from_str(line).map_err(|e| format!("bad agent-browser output: {e}"))?;
    if v["success"].as_bool() == Some(true) {
        Ok(v["data"].clone())
    } else {
        Err(v["error"].as_str().unwrap_or("agent-browser failed").to_string())
    }
}

/// Run JavaScript in the main page and return its value.
pub fn eval(js: &str) -> Result<Value, String> {
    let data = run(&["eval", js])?;
    Ok(data.get("result").cloned().unwrap_or(data))
}
