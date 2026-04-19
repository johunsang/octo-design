use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AgentId {
    Kimi,
    Claude,
    Codex,
}

impl AgentId {
    pub fn all() -> &'static [AgentId] {
        &[AgentId::Kimi, AgentId::Claude, AgentId::Codex]
    }
    pub fn from_str(s: &str) -> Option<AgentId> {
        match s {
            "kimi" => Some(AgentId::Kimi),
            "claude" => Some(AgentId::Claude),
            "codex" => Some(AgentId::Codex),
            _ => None,
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            AgentId::Kimi => "kimi",
            AgentId::Claude => "claude",
            AgentId::Codex => "codex",
        }
    }
    pub fn display_name(self) -> &'static str {
        match self {
            AgentId::Kimi => "Kimi Code",
            AgentId::Claude => "Claude Code",
            AgentId::Codex => "Codex CLI",
        }
    }
    pub fn binary_names(self) -> &'static [&'static str] {
        match self {
            AgentId::Kimi => &["kimi"],
            AgentId::Claude => &["claude"],
            AgentId::Codex => &["codex", "openai-codex", "codex-cli"],
        }
    }
    pub fn login_cmd(self) -> &'static str {
        match self {
            AgentId::Kimi => "kimi login",
            AgentId::Claude => "claude login",
            AgentId::Codex => "codex login",
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgentInfo {
    pub id: String,
    pub display_name: String,
    pub installed: bool,
    pub path: String,
    pub version: String,
    pub logged_in: bool,
    pub login_cmd: String,
}

pub fn find_binary(id: AgentId) -> Option<PathBuf> {
    let home = dirs::home_dir();
    let extra_dirs = ["/usr/local/bin", "/opt/homebrew/bin"];
    for name in id.binary_names() {
        if let Some(h) = &home {
            let candidate = h.join(".local/bin").join(name);
            if candidate.exists() {
                return Some(candidate);
            }
        }
        for d in &extra_dirs {
            let candidate = PathBuf::from(d).join(name);
            if candidate.exists() {
                return Some(candidate);
            }
        }
        if let Ok(output) = Command::new("which").arg(name).output() {
            if output.status.success() {
                let p = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !p.is_empty() {
                    return Some(PathBuf::from(p));
                }
            }
        }
    }
    None
}

pub fn get_version(path: &std::path::Path) -> String {
    Command::new(path)
        .arg("--version")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .or_else(|| {
            Command::new(path)
                .arg("-V")
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
        })
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

pub fn check_logged_in(id: AgentId) -> bool {
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => return false,
    };
    match id {
        AgentId::Kimi => {
            home.join(".kimi").join("session.json").exists()
                || home.join(".kimi").join("config.toml").exists()
                || home.join(".kimi-cli").exists()
        }
        AgentId::Claude => {
            home.join(".claude").join("auth.json").exists()
                || home.join(".claude").join("config.json").exists()
                || home.join(".claude.json").exists()
                || home.join(".config").join("claude").exists()
        }
        AgentId::Codex => {
            home.join(".codex").exists() || home.join(".openai").exists()
        }
    }
}

pub fn info(id: AgentId) -> AgentInfo {
    let path = find_binary(id);
    let (installed, path_str, version) = match &path {
        Some(p) => (true, p.display().to_string(), get_version(p)),
        None => (false, String::new(), String::new()),
    };
    AgentInfo {
        id: id.id().to_string(),
        display_name: id.display_name().to_string(),
        installed,
        path: path_str,
        version,
        logged_in: check_logged_in(id),
        login_cmd: id.login_cmd().to_string(),
    }
}

/// 에이전트별 비대화형 실행 명령 구성
/// session_marker: None → 새 세션, Some(_) → 이전 세션 이어서
/// Kimi 는 실제 UUID 를 사용, Claude/Codex 는 "--continue / --last" 로 단순화.
pub fn build_args(id: AgentId, session_marker: Option<&str>, prompt: &str) -> Vec<String> {
    match id {
        AgentId::Kimi => {
            let mut args = Vec::new();
            if let Some(s) = session_marker {
                args.push("-r".into());
                args.push(s.into());
            }
            args.push("--quiet".into());
            args.push("-p".into());
            args.push(prompt.into());
            args
        }
        AgentId::Claude => {
            let mut args = Vec::new();
            if session_marker.is_some() {
                args.push("--continue".into());
            }
            args.push("--print".into());
            args.push(prompt.into());
            args
        }
        AgentId::Codex => {
            let mut args = vec!["exec".into()];
            if session_marker.is_some() {
                args.push("resume".into());
                args.push("--last".into());
            }
            args.push(prompt.into());
            args
        }
    }
}

pub fn extract_session_id(id: AgentId, text: &str) -> (String, Option<String>) {
    match id {
        AgentId::Kimi => {
            let mut session = None;
            let mut lines: Vec<String> = Vec::new();
            for line in text.lines() {
                let trimmed = line.trim_start();
                if let Some(rest) = trimmed.strip_prefix("To resume this session: kimi -r ") {
                    session = Some(rest.trim().to_string());
                } else {
                    lines.push(line.to_string());
                }
            }
            (lines.join("\n").trim().to_string(), session)
        }
        AgentId::Claude | AgentId::Codex => {
            // 실제 세션 ID 를 stdout 에서 추출하기 어려움. "ACTIVE" 마커로 표시해
            // 다음 호출부터 --continue / resume --last 를 붙이도록 한다.
            (text.trim().to_string(), Some("ACTIVE".to_string()))
        }
    }
}
