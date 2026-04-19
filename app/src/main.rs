#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agents;
mod preset;

use agents::{AgentId, AgentInfo};
use tauri::{Emitter, Manager};
use tokio::io::AsyncWriteExt;
use tokio::sync::Mutex as TokioMutex;

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command as AsyncCommand;

#[derive(Serialize, Deserialize, Clone)]
struct AppStatus {
    current_agent: String,
    agents: Vec<AgentInfo>,
    session_id: Option<String>,
    work_dir: String,
    preview_url: Option<String>,
    preset_enabled: bool,
}

#[derive(Serialize, Deserialize, Clone)]
struct FileEntry {
    name: String,
    path: String,
    is_dir: bool,
}

struct AppState {
    session_id: Mutex<Option<String>>,
    work_dir: Mutex<PathBuf>,
    preview_url: Mutex<Option<String>>,
    preset_enabled: Mutex<bool>,
    current_agent: Mutex<AgentId>,
    login_stdin: TokioMutex<Option<tokio::process::ChildStdin>>,
}

// 에이전트 발견/인증 로직은 agents.rs 로 이동.

#[tauri::command]
async fn get_status(state: tauri::State<'_, AppState>) -> Result<AppStatus, String> {
    let agent_list: Vec<AgentInfo> = AgentId::all().iter().map(|&a| agents::info(a)).collect();
    let current = state.current_agent.lock().unwrap();
    Ok(AppStatus {
        current_agent: current.id().to_string(),
        agents: agent_list,
        session_id: state.session_id.lock().unwrap().clone(),
        work_dir: state.work_dir.lock().unwrap().display().to_string(),
        preview_url: state.preview_url.lock().unwrap().clone(),
        preset_enabled: *state.preset_enabled.lock().unwrap(),
    })
}

#[tauri::command]
async fn set_agent(
    agent: String,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let id = AgentId::from_str(&agent).ok_or_else(|| format!("알 수 없는 에이전트: {}", agent))?;
    *state.current_agent.lock().unwrap() = id;
    state.session_id.lock().unwrap().take();
    Ok(())
}

#[tauri::command]
async fn set_preset_enabled(
    enabled: bool,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    *state.preset_enabled.lock().unwrap() = enabled;
    Ok(())
}

#[tauri::command]
async fn get_preset_text() -> Result<String, String> {
    Ok(preset::DESIGN_PRESET.to_string())
}

#[derive(Serialize, Deserialize, Clone)]
struct ChatEntry {
    role: String,
    content: String,
    timestamp: u64,
}

fn chat_log_path(work_dir: &Path) -> PathBuf {
    work_dir.join(".octo").join("chat.json")
}

#[tauri::command]
async fn load_chat_history(state: tauri::State<'_, AppState>) -> Result<Vec<ChatEntry>, String> {
    let root = state.work_dir.lock().unwrap().clone();
    let p = chat_log_path(&root);
    if !p.exists() {
        return Ok(vec![]);
    }
    let text = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
    Ok(serde_json::from_str(&text).unwrap_or_default())
}

#[tauri::command]
async fn append_chat_entry(
    entry: ChatEntry,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let root = state.work_dir.lock().unwrap().clone();
    let p = chat_log_path(&root);
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut list: Vec<ChatEntry> = if p.exists() {
        let text = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
        serde_json::from_str(&text).unwrap_or_default()
    } else {
        vec![]
    };
    list.push(entry);
    let text = serde_json::to_string_pretty(&list).map_err(|e| e.to_string())?;
    std::fs::write(&p, text).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn clear_chat_history(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let root = state.work_dir.lock().unwrap().clone();
    let p = chat_log_path(&root);
    if p.exists() {
        std::fs::remove_file(&p).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn set_work_dir(path: String, state: tauri::State<'_, AppState>) -> Result<(), String> {
    let p = PathBuf::from(&path);
    if !p.exists() || !p.is_dir() {
        return Err(format!("디렉토리 없음: {}", path));
    }
    *state.work_dir.lock().unwrap() = p;
    state.session_id.lock().unwrap().take();
    *state.preview_url.lock().unwrap() = None;
    Ok(())
}

#[tauri::command]
async fn new_session(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.session_id.lock().unwrap().take();
    Ok(())
}

#[derive(Serialize, Deserialize, Clone)]
struct Project {
    name: String,
    path: String,
}

#[tauri::command]
async fn list_projects() -> Result<Vec<Project>, String> {
    let root = app_workspace_root();
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&root) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                out.push(Project {
                    name,
                    path: e.path().display().to_string(),
                });
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

#[tauri::command]
async fn create_project(
    name: String,
    state: tauri::State<'_, AppState>,
) -> Result<Project, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("이름이 비어 있습니다".into());
    }
    let invalid: &[char] = &['/', '\\', ':', '?', '*', '"', '<', '>', '|'];
    if name.chars().any(|c| invalid.contains(&c)) {
        return Err(format!("파일명에 사용할 수 없는 문자: {:?}", invalid));
    }
    let root = app_workspace_root();
    let dir = root.join(name);
    if dir.exists() {
        return Err("이미 존재하는 프로젝트".into());
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    *state.work_dir.lock().unwrap() = dir.clone();
    state.session_id.lock().unwrap().take();
    *state.preview_url.lock().unwrap() = None;
    Ok(Project {
        name: name.to_string(),
        path: dir.display().to_string(),
    })
}

#[tauri::command]
async fn get_workspace_root() -> Result<String, String> {
    Ok(app_workspace_root().display().to_string())
}

#[tauri::command]
async fn rename_project(
    old_name: String,
    new_name: String,
    state: tauri::State<'_, AppState>,
) -> Result<Project, String> {
    let new_name = new_name.trim();
    if new_name.is_empty() {
        return Err("새 이름이 비어있습니다".into());
    }
    let invalid: &[char] = &['/', '\\', ':', '?', '*', '"', '<', '>', '|'];
    if new_name.chars().any(|c| invalid.contains(&c)) {
        return Err("파일명에 사용할 수 없는 문자 포함".into());
    }
    let root = app_workspace_root();
    let old_path = root.join(&old_name);
    let new_path = root.join(new_name);
    if !old_path.exists() {
        return Err("원본 프로젝트를 찾을 수 없습니다".into());
    }
    if new_path.exists() {
        return Err("같은 이름의 프로젝트가 이미 있습니다".into());
    }
    std::fs::rename(&old_path, &new_path).map_err(|e| e.to_string())?;
    // 현재 작업 디렉토리가 그 프로젝트면 업데이트
    let mut wd = state.work_dir.lock().unwrap();
    if *wd == old_path {
        *wd = new_path.clone();
    }
    Ok(Project {
        name: new_name.to_string(),
        path: new_path.display().to_string(),
    })
}

#[tauri::command]
async fn delete_project(
    name: String,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let root = app_workspace_root();
    let target = root.join(&name);
    if !target.exists() || !target.is_dir() {
        return Err("프로젝트를 찾을 수 없습니다".into());
    }
    std::fs::remove_dir_all(&target).map_err(|e| e.to_string())?;
    // 현재 작업 디렉토리가 삭제된 프로젝트면 루트로 이동
    let mut wd = state.work_dir.lock().unwrap();
    if *wd == target {
        *wd = root;
        state.session_id.lock().unwrap().take();
    }
    Ok(())
}

#[tauri::command]
async fn list_workspace(state: tauri::State<'_, AppState>) -> Result<Vec<FileEntry>, String> {
    let root = state.work_dir.lock().unwrap().clone();
    list_dir_flat(&root, &root, 4, &mut Vec::new())
        .map_err(|e| e.to_string())
}

fn list_dir_flat(
    root: &Path,
    dir: &Path,
    max_depth: usize,
    out: &mut Vec<FileEntry>,
) -> std::io::Result<Vec<FileEntry>> {
    if max_depth == 0 || !dir.is_dir() {
        return Ok(out.clone());
    }
    let mut entries: Vec<_> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .collect();
    entries.sort_by_key(|e| (e.file_type().map(|t| !t.is_dir()).unwrap_or(true), e.file_name()));
    for e in entries {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name == "target" || name == "node_modules" || name == "dist" {
            continue;
        }
        let rel = e.path().strip_prefix(root).unwrap_or(&e.path()).to_string_lossy().to_string();
        let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
        out.push(FileEntry {
            name,
            path: rel,
            is_dir,
        });
        if is_dir {
            list_dir_flat(root, &e.path(), max_depth - 1, out)?;
        }
    }
    Ok(out.clone())
}

#[tauri::command]
async fn read_workspace_file(
    path: String,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    let root = state.work_dir.lock().unwrap().clone();
    let target = resolve_within(&root, &path)?;
    std::fs::read_to_string(&target).map_err(|e| e.to_string())
}

#[tauri::command]
async fn write_workspace_file(
    path: String,
    content: String,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let root = state.work_dir.lock().unwrap().clone();
    let target = resolve_within(&root, &path)?;
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&target, content).map_err(|e| e.to_string())?;
    Ok(())
}

fn resolve_within(root: &Path, rel: &str) -> Result<PathBuf, String> {
    let target = root.join(rel);
    let canonical_target = target.canonicalize().unwrap_or(target.clone());
    let canonical_root = root.canonicalize().unwrap_or(root.to_path_buf());
    if !canonical_target.starts_with(&canonical_root) {
        return Err(format!("경로가 작업 디렉토리 밖에 있음: {}", rel));
    }
    Ok(target)
}

fn find_free_port(start: u16) -> Option<u16> {
    for p in start..start + 50 {
        if std::net::TcpListener::bind(("127.0.0.1", p)).is_ok() {
            return Some(p);
        }
    }
    None
}

#[tauri::command]
async fn ensure_preview(
    port: Option<u16>,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    {
        let current = state.preview_url.lock().unwrap().clone();
        if let Some(url) = current {
            return Ok(url);
        }
    }
    let root = state.work_dir.lock().unwrap().clone();
    let start = port.unwrap_or(4173);
    let chosen = find_free_port(start)
        .ok_or_else(|| format!("빈 포트를 찾지 못했습니다 ({} 이상 50개 모두 사용 중)", start))?;
    let url = kimi_code::preview::start(root, chosen)
        .await
        .map_err(|e| format!("프리뷰 서버 시작 실패 (port {}): {}", chosen, e))?;
    *state.preview_url.lock().unwrap() = Some(url.clone());
    Ok(url)
}

#[tauri::command]
async fn send_message(
    message: String,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    let agent = *state.current_agent.lock().unwrap();
    let binary = agents::find_binary(agent)
        .ok_or_else(|| format!("{} CLI 를 찾을 수 없습니다.", agent.display_name()))?;
    let session_id = state.session_id.lock().unwrap().clone();
    let work_dir = state.work_dir.lock().unwrap().clone();

    let preset_enabled = *state.preset_enabled.lock().unwrap();
    let final_message = if preset_enabled && session_id.is_none() {
        format!("{}{}", preset::build_prefix(), message)
    } else {
        message.clone()
    };

    let args = agents::build_args(agent, session_id.as_deref(), &final_message);
    let mut cmd = AsyncCommand::new(&binary);
    cmd.current_dir(&work_dir);
    for a in &args {
        cmd.arg(a);
    }
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| format!("{} 실행 실패: {}", agent.display_name(), e))?;

    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();

    let mut out_text = String::new();
    let mut err_text = String::new();
    let stdout_reader = BufReader::new(stdout);
    let stderr_reader = BufReader::new(stderr);

    let (a, b) = tokio::join!(
        read_all(stdout_reader, &mut out_text),
        read_all(stderr_reader, &mut err_text),
    );
    a.map_err(|e| e.to_string())?;
    b.map_err(|e| e.to_string())?;

    let status = child.wait().await.map_err(|e| e.to_string())?;
    if !status.success() {
        return Err(format!(
            "{} 실패 (exit {}):\n{}",
            agent.display_name(),
            status.code().unwrap_or(-1),
            if !err_text.is_empty() { &err_text } else { &out_text }
        ));
    }

    let (answer, session) = agents::extract_session_id(agent, &out_text);
    if let Some(id) = session {
        *state.session_id.lock().unwrap() = Some(id);
    }
    Ok(answer)
}

async fn read_all<R: tokio::io::AsyncRead + Unpin>(
    mut r: BufReader<R>,
    buf: &mut String,
) -> std::io::Result<()> {
    let mut line = String::new();
    loop {
        line.clear();
        let n = r.read_line(&mut line).await?;
        if n == 0 {
            return Ok(());
        }
        buf.push_str(&line);
    }
}

#[tauri::command]
async fn start_login(
    agent: Option<String>,
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let id = match agent {
        Some(a) => AgentId::from_str(&a).ok_or_else(|| format!("알 수 없는 에이전트: {}", a))?,
        None => *state.current_agent.lock().unwrap(),
    };
    let binary = agents::find_binary(id)
        .ok_or_else(|| format!("{} CLI 없음", id.display_name()))?;

    {
        let mut lock = state.login_stdin.lock().await;
        if lock.is_some() {
            return Err("이미 로그인 진행 중입니다. 먼저 취소하세요.".into());
        }
        *lock = None;
    }

    let mut cmd = AsyncCommand::new(&binary);
    cmd.arg("login");
    cmd.stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("login 실행 실패: {}", e))?;

    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let stdin = child.stdin.take().unwrap();

    {
        let mut lock = state.login_stdin.lock().await;
        *lock = Some(stdin);
    }

    let app_out = app.clone();
    tokio::spawn(async move {
        let mut reader = tokio::io::BufReader::new(stdout);
        let mut buf = [0u8; 1024];
        use tokio::io::AsyncReadExt;
        loop {
            match reader.read(&mut buf).await {
                Ok(0) => break,
                Ok(n) => {
                    let s = String::from_utf8_lossy(&buf[..n]).to_string();
                    let _ = app_out.emit("login-output", s.clone());
                    auto_open_urls(&s);
                }
                Err(_) => break,
            }
        }
    });

    let app_err = app.clone();
    tokio::spawn(async move {
        let mut reader = tokio::io::BufReader::new(stderr);
        let mut buf = [0u8; 1024];
        use tokio::io::AsyncReadExt;
        loop {
            match reader.read(&mut buf).await {
                Ok(0) => break,
                Ok(n) => {
                    let s = String::from_utf8_lossy(&buf[..n]).to_string();
                    let _ = app_err.emit("login-output", s.clone());
                    auto_open_urls(&s);
                }
                Err(_) => break,
            }
        }
    });

    let app_exit = app.clone();
    let state_clone = app.state::<AppState>();
    let _ = state_clone;
    tokio::spawn(async move {
        let status = child.wait().await;
        let st = app_exit.state::<AppState>();
        {
            let mut lock = st.login_stdin.lock().await;
            *lock = None;
        }
        let exit_code = status.ok().and_then(|s| s.code()).unwrap_or(-1);
        let _ = app_exit.emit("login-exit", exit_code);
    });

    Ok(())
}

fn auto_open_urls(text: &str) {
    let re = regex_lite_find_urls(text);
    for url in re {
        let _ = open_url(&url);
    }
}

fn regex_lite_find_urls(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for word in text.split_whitespace() {
        let clean = word.trim_matches(|c: char| !c.is_ascii() || c == '"' || c == '\'' || c == '(' || c == ')' || c == '[' || c == ']' || c == ',' || c == '.');
        if clean.starts_with("http://") || clean.starts_with("https://") {
            if seen.insert(clean.to_string()) {
                out.push(clean.to_string());
            }
        }
    }
    out
}

fn open_url(url: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    Command::new("open").arg(url).spawn().map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    Command::new("xdg-open").arg(url).spawn().map_err(|e| e.to_string())?;
    #[cfg(target_os = "windows")]
    Command::new("cmd").args(["/C", "start", url]).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn send_login_input(
    text: String,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let mut lock = state.login_stdin.lock().await;
    let stdin = lock
        .as_mut()
        .ok_or_else(|| "로그인 세션이 없습니다".to_string())?;
    let mut payload = text;
    if !payload.ends_with('\n') {
        payload.push('\n');
    }
    stdin
        .write_all(payload.as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    stdin.flush().await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn cancel_login(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let mut lock = state.login_stdin.lock().await;
    if let Some(mut stdin) = lock.take() {
        let _ = stdin.shutdown().await;
    }
    Ok(())
}

#[tauri::command]
async fn open_login_terminal(
    agent: Option<String>,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let id = match agent {
        Some(a) => AgentId::from_str(&a).ok_or_else(|| format!("알 수 없는 에이전트: {}", a))?,
        None => *state.current_agent.lock().unwrap(),
    };
    let login_cmd = id.login_cmd();
    #[cfg(target_os = "macos")]
    {
        let script = format!(r#"tell application "Terminal" to do script "{}""#, login_cmd);
        Command::new("osascript")
            .args(["-e", &script])
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("x-terminal-emulator")
            .args(["-e", "sh", "-c", login_cmd])
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "cmd", "/K", login_cmd])
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn export_screenshot(
    input_path: String,
    output_path: String,
    width: Option<u32>,
    height: Option<u32>,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    let root = state.work_dir.lock().unwrap().clone();
    let input = if std::path::Path::new(&input_path).is_absolute() {
        PathBuf::from(&input_path)
    } else {
        root.join(&input_path)
    };
    let output = PathBuf::from(&output_path);
    // 우선순위: 명시적 인자 > HTML 에서 감지된 크기 > 기본값
    let (dw, dh) = std::fs::read_to_string(&input)
        .ok()
        .and_then(|s| detect_slide_size(&s))
        .unwrap_or((1920, 1200));
    let w = width.unwrap_or(dw);
    let h = height.unwrap_or(dh);

    let ext = output
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png")
        .to_lowercase();

    if ext == "jpg" || ext == "jpeg" {
        let tmp = output.with_extension("png");
        kimi_code::export::screenshot(&input, &tmp, w, h).map_err(|e| e.to_string())?;
        let img = image::ImageReader::open(&tmp)
            .map_err(|e| e.to_string())?
            .decode()
            .map_err(|e| e.to_string())?;
        img.save(&output).map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&tmp);
    } else {
        kimi_code::export::screenshot(&input, &output, w, h).map_err(|e| e.to_string())?;
    }
    Ok(output.display().to_string())
}

#[tauri::command]
async fn export_pptx(
    images: Vec<String>,
    output_path: String,
    slide_width_px: Option<u64>,
    slide_height_px: Option<u64>,
) -> Result<String, String> {
    if images.is_empty() {
        return Err("이미지가 하나도 없습니다".into());
    }
    let paths: Vec<PathBuf> = images.iter().map(PathBuf::from).collect();
    let w_px = slide_width_px.unwrap_or(1920) as i64;
    let h_px = slide_height_px.unwrap_or(1080) as i64;
    let w_emu = w_px * 9525;
    let h_emu = h_px * 9525;
    kimi_code::pptx::build(&paths, &PathBuf::from(&output_path), w_emu, h_emu)
        .map_err(|e| e.to_string())?;
    Ok(output_path)
}

#[tauri::command]
async fn export_standalone(
    input_path: String,
    output_path: String,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    let root = state.work_dir.lock().unwrap().clone();
    let input = if std::path::Path::new(&input_path).is_absolute() {
        PathBuf::from(&input_path)
    } else {
        root.join(&input_path)
    };
    let output = PathBuf::from(&output_path);
    kimi_code::inliner::inline(&input, &output).map_err(|e| e.to_string())?;
    Ok(output.display().to_string())
}

#[tauri::command]
async fn capture_url(
    url: String,
    filename: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    let root = state.work_dir.lock().unwrap().clone();
    let w = width.unwrap_or(1440);
    let h = height.unwrap_or(900);
    let name = filename.unwrap_or_else(|| {
        let slug = url
            .replace("https://", "")
            .replace("http://", "")
            .replace('/', "_")
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '.')
            .collect::<String>();
        format!("assets/capture_{}.png", if slug.is_empty() { "site".into() } else { slug.chars().take(60).collect::<String>() })
    });
    let target = root.join(&name);
    kimi_code::export::screenshot_url(&url, &target, w, h).map_err(|e| e.to_string())?;
    Ok(name)
}

#[tauri::command]
async fn save_image_bytes(
    bytes: Vec<u8>,
    filename: String,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    let root = state.work_dir.lock().unwrap().clone();
    let assets = root.join("assets");
    std::fs::create_dir_all(&assets).map_err(|e| e.to_string())?;
    let safe_name = filename
        .chars()
        .filter(|c| c.is_alphanumeric() || "_.-".contains(*c))
        .collect::<String>();
    let final_name = if safe_name.is_empty() { "image.png".into() } else { safe_name };
    let target = assets.join(&final_name);
    std::fs::write(&target, bytes).map_err(|e| e.to_string())?;
    Ok(format!("assets/{}", final_name))
}

#[derive(Serialize, Deserialize, Clone)]
struct Snapshot {
    timestamp: String,
    path: String,
    label: String,
}

#[tauri::command]
async fn snapshot_file(
    path: String,
    state: tauri::State<'_, AppState>,
) -> Result<Snapshot, String> {
    let root = state.work_dir.lock().unwrap().clone();
    let src = resolve_within(&root, &path)?;
    if !src.exists() {
        return Err("파일이 존재하지 않습니다".into());
    }
    let ts = chrono_like_timestamp();
    let versions_dir = root.join(".kimi-versions").join(&path);
    std::fs::create_dir_all(&versions_dir).map_err(|e| e.to_string())?;
    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("txt");
    let snapshot_name = format!("{}.{}", ts, ext);
    let target = versions_dir.join(&snapshot_name);
    std::fs::copy(&src, &target).map_err(|e| e.to_string())?;
    Ok(Snapshot {
        timestamp: ts.clone(),
        path: format!(".kimi-versions/{}/{}", path, snapshot_name),
        label: format!("{} — {}", path, ts),
    })
}

#[tauri::command]
async fn list_snapshots(
    path: String,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<Snapshot>, String> {
    let root = state.work_dir.lock().unwrap().clone();
    let versions_dir = root.join(".kimi-versions").join(&path);
    if !versions_dir.exists() {
        return Ok(vec![]);
    }
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&versions_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let fname = entry.file_name().to_string_lossy().to_string();
        let ts = fname.split('.').next().unwrap_or("").to_string();
        out.push(Snapshot {
            timestamp: ts.clone(),
            path: format!(".kimi-versions/{}/{}", path, fname),
            label: format!("{} — {}", path, ts),
        });
    }
    out.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    Ok(out)
}

#[tauri::command]
async fn restore_snapshot(
    snapshot_path: String,
    target_path: String,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let root = state.work_dir.lock().unwrap().clone();
    let snap = resolve_within(&root, &snapshot_path)?;
    let target = resolve_within(&root, &target_path)?;
    std::fs::copy(&snap, &target).map_err(|e| e.to_string())?;
    Ok(())
}

fn chrono_like_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = secs / 86400;
    let rem = secs % 86400;
    let h = rem / 3600;
    let m = (rem % 3600) / 60;
    let s = rem % 60;
    // Rough date calculation (not precise but monotonic)
    let year = 1970 + (days / 365);
    let day_of_year = days % 365;
    format!("{:04}-{:03}T{:02}{:02}{:02}", year, day_of_year, h, m, s)
}

#[tauri::command]
async fn export_pdf(
    input_path: String,
    output_path: String,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    let root = state.work_dir.lock().unwrap().clone();
    let input = if std::path::Path::new(&input_path).is_absolute() {
        PathBuf::from(&input_path)
    } else {
        root.join(&input_path)
    };
    let output = PathBuf::from(&output_path);
    kimi_code::export::print_pdf(&input, &output).map_err(|e| e.to_string())?;
    Ok(output.display().to_string())
}

/// HTML 의 <deck-stage width height> 또는 <section> 레이아웃에서 슬라이드 크기 추출
fn detect_slide_size(html: &str) -> Option<(u32, u32)> {
    let re = regex::Regex::new(r#"(?i)<deck-stage[^>]*width\s*=\s*"(\d+)"[^>]*height\s*=\s*"(\d+)""#).ok()?;
    if let Some(cap) = re.captures(html) {
        let w: u32 = cap.get(1)?.as_str().parse().ok()?;
        let h: u32 = cap.get(2)?.as_str().parse().ok()?;
        return Some((w, h));
    }
    let re2 = regex::Regex::new(r#"(?i)\.card\s*\{[^}]*width\s*:\s*(\d+)px[^}]*height\s*:\s*(\d+)px"#).ok()?;
    if let Some(cap) = re2.captures(html) {
        let w: u32 = cap.get(1)?.as_str().parse().ok()?;
        let h: u32 = cap.get(2)?.as_str().parse().ok()?;
        return Some((w, h));
    }
    None
}

/// HTML 파일의 각 <section> 을 순회하며 별도 이미지로 렌더
/// deck_stage 기반 덱을 슬라이드별로 나눠서 저장할 때 사용
#[tauri::command]
async fn export_slides_images(
    input_path: String,
    output_dir: String,
    format: String, // "png" | "jpg"
    state: tauri::State<'_, AppState>,
) -> Result<Vec<String>, String> {
    let root = state.work_dir.lock().unwrap().clone();
    let input = if std::path::Path::new(&input_path).is_absolute() {
        PathBuf::from(&input_path)
    } else {
        root.join(&input_path)
    };
    let html = std::fs::read_to_string(&input).map_err(|e| e.to_string())?;
    let (w, h) = detect_slide_size(&html).unwrap_or((1920, 1080));

    // section 개수 카운트
    let section_re = regex::Regex::new(r#"(?i)<section\b"#).map_err(|e| e.to_string())?;
    let count = section_re.find_iter(&html).count();
    if count == 0 {
        return Err("HTML 에 <section> 이 없습니다".into());
    }

    let out_dir = PathBuf::from(&output_dir);
    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

    let preview_url = state
        .preview_url
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| "프리뷰 서버가 실행 중이지 않습니다".to_string())?;
    let rel = input.strip_prefix(&root).unwrap_or(&input).to_string_lossy().to_string();

    let mut saved = Vec::new();
    for i in 0..count {
        // URL fragment 로 슬라이드 인덱스 전달 — deck_stage 가 해석하거나 JS 로 직접 indexing
        let url = format!(
            "{}/{}?slide={}",
            preview_url.trim_end_matches('/'),
            url_encode_path(&rel),
            i
        );
        let out_name = format!("slide_{:02}.{}", i + 1, format);
        let out_path = out_dir.join(&out_name);
        let png_tmp = if format == "jpg" || format == "jpeg" {
            out_path.with_extension("png")
        } else {
            out_path.clone()
        };
        kimi_code::export::screenshot_url(&url, &png_tmp, w, h)
            .map_err(|e| format!("슬라이드 {}: {}", i + 1, e))?;
        if format == "jpg" || format == "jpeg" {
            let img = image::ImageReader::open(&png_tmp)
                .map_err(|e| e.to_string())?
                .decode()
                .map_err(|e| e.to_string())?;
            img.save(&out_path).map_err(|e| e.to_string())?;
            let _ = std::fs::remove_file(&png_tmp);
        }
        saved.push(out_path.display().to_string());
    }
    Ok(saved)
}

/// HTML 의 각 슬라이드를 렌더해서 PPTX 로 묶어 내보냄
#[tauri::command]
async fn export_html_pptx(
    input_path: String,
    output_path: String,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    let root = state.work_dir.lock().unwrap().clone();
    let input = if std::path::Path::new(&input_path).is_absolute() {
        PathBuf::from(&input_path)
    } else {
        root.join(&input_path)
    };
    let html = std::fs::read_to_string(&input).map_err(|e| e.to_string())?;
    let (w, h) = detect_slide_size(&html).unwrap_or((1920, 1080));

    // 임시 디렉토리에 슬라이드 렌더
    let tmp = std::env::temp_dir().join(format!(
        "octo-pptx-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;

    let section_re = regex::Regex::new(r#"(?i)<section\b"#).map_err(|e| e.to_string())?;
    let count = section_re.find_iter(&html).count();
    if count == 0 {
        return Err("HTML 에 <section> 이 없습니다".into());
    }

    let preview_url = state
        .preview_url
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| "프리뷰 서버가 실행 중이지 않습니다".to_string())?;
    let rel = input.strip_prefix(&root).unwrap_or(&input).to_string_lossy().to_string();

    let mut images: Vec<PathBuf> = Vec::new();
    for i in 0..count {
        let url = format!(
            "{}/{}?slide={}",
            preview_url.trim_end_matches('/'),
            url_encode_path(&rel),
            i
        );
        let p = tmp.join(format!("slide_{:02}.png", i + 1));
        kimi_code::export::screenshot_url(&url, &p, w, h).map_err(|e| e.to_string())?;
        images.push(p);
    }

    let output = PathBuf::from(&output_path);
    let w_emu = (w as i64) * 9525;
    let h_emu = (h as i64) * 9525;
    kimi_code::pptx::build(&images, &output, w_emu, h_emu).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(output.display().to_string())
}

#[tauri::command]
async fn open_preview_window(
    path: String,
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let preview_url = state
        .preview_url
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| "프리뷰 서버가 실행 중이지 않습니다".to_string())?;
    let full_url = format!(
        "{}/{}",
        preview_url.trim_end_matches('/'),
        url_encode_path(&path)
    );
    let parsed: tauri::Url = full_url
        .parse()
        .map_err(|e: url::ParseError| format!("URL parse: {}", e))?;
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let label = format!("pv-{}", ms);
    tauri::WebviewWindowBuilder::new(&app, &label, tauri::WebviewUrl::External(parsed))
        .title(&path)
        .inner_size(1280.0, 900.0)
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn url_encode_path(p: &str) -> String {
    p.split('/')
        .map(|seg| {
            seg.bytes()
                .map(|b| {
                    if b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'_' || b == b'~' {
                        (b as char).to_string()
                    } else {
                        format!("%{:02X}", b)
                    }
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("/")
}

#[tauri::command]
async fn export_project_images(
    output_path: String,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    use std::io::Write;
    let root = state.work_dir.lock().unwrap().clone();
    let out = PathBuf::from(&output_path);
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    // 먼저 포함할 파일을 수집
    let mut included: Vec<PathBuf> = Vec::new();
    for entry in walkdir::WalkDir::new(&root)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            !name.starts_with('.')
                && name != "target"
                && name != "node_modules"
                && name != ".kimi-versions"
                && name != ".octo"
        })
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();
        // 디자인 관련 파일 (이미지 + HTML/CSS/JS + 폰트 + PDF)
        let is_asset = matches!(
            ext.as_str(),
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "ico"
                | "html" | "htm" | "css" | "js" | "mjs" | "jsx" | "ts" | "tsx"
                | "json" | "md" | "txt"
                | "pdf" | "woff" | "woff2" | "ttf" | "otf"
        );
        if !is_asset {
            continue;
        }
        included.push(path.to_path_buf());
    }

    if included.is_empty() {
        return Err("프로젝트에 내보낼 파일이 없습니다.".into());
    }

    let file = std::fs::File::create(&out).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for path in &included {
        let rel = path.strip_prefix(&root).unwrap_or(path);
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let name = rel.to_string_lossy().replace('\\', "/");
        zip.start_file(&name, opts).map_err(|e| e.to_string())?;
        zip.write_all(&bytes).map_err(|e| e.to_string())?;
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(format!("{} ({}개 파일)", out.display(), included.len()))
}

#[tauri::command]
async fn open_path(path: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    Command::new("open").arg(&path).spawn().map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    Command::new("xdg-open").arg(&path).spawn().map_err(|e| e.to_string())?;
    #[cfg(target_os = "windows")]
    Command::new("cmd").args(["/C", "start", &path]).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

fn app_workspace_root() -> PathBuf {
    let base = dirs::document_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    let root = base.join("옥토디자인");
    let _ = std::fs::create_dir_all(&root);
    root
}

fn main() {
    let default_dir = app_workspace_root();
    let initial_agent = AgentId::all()
        .iter()
        .find(|a| agents::find_binary(**a).is_some())
        .copied()
        .unwrap_or(AgentId::Kimi);
    let app_state = AppState {
        session_id: Mutex::new(None),
        work_dir: Mutex::new(default_dir),
        preview_url: Mutex::new(None),
        preset_enabled: Mutex::new(true),
        current_agent: Mutex::new(initial_agent),
        login_stdin: TokioMutex::new(None),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            get_status,
            set_agent,
            set_work_dir,
            new_session,
            list_projects,
            create_project,
            rename_project,
            delete_project,
            get_workspace_root,
            list_workspace,
            read_workspace_file,
            write_workspace_file,
            ensure_preview,
            send_message,
            open_login_terminal,
            start_login,
            send_login_input,
            cancel_login,
            load_chat_history,
            append_chat_entry,
            clear_chat_history,
            open_path,
            export_project_images,
            open_preview_window,
            export_slides_images,
            export_html_pptx,
            set_preset_enabled,
            get_preset_text,
            export_screenshot,
            export_pdf,
            export_pptx,
            export_standalone,
            capture_url,
            save_image_bytes,
            snapshot_file,
            list_snapshots,
            restore_snapshot,
        ])
        .run(tauri::generate_context!())
        .expect("tauri run");
}
