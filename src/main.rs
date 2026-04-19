mod api;
mod config;
mod export;
mod github;
mod inliner;
mod pptx;
mod preview;
mod prompt;
mod questions;
mod settings;
mod starters;
mod state;
mod tools;
mod webfetch;

use anyhow::{anyhow, Result};
use api::{KimiClient, Message};
use clap::{Parser, Subcommand};
use colored::Colorize;
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;
use state::SharedState;

#[derive(Parser)]
#[command(name = "kimi", version, about = "키미 코드 디자인 — Kimi 기반 CLI")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    /// 한 번만 호출하고 종료할 프롬프트 (없으면 REPL)
    #[arg(trailing_var_arg = true)]
    prompt: Vec<String>,
}

#[derive(Subcommand)]
enum Command {
    /// 설정 화면 열기 (API 키·모델·base_url)
    Settings,
    /// API 키 저장 (스크립트용)
    SetKey {
        #[arg(long)]
        key: Option<String>,
    },
    /// 현재 설정 표시
    Config,
    /// 모델 변경
    SetModel { model: String },
    /// 로컬 프리뷰 서버만 실행 (에이전트 없이)
    Preview {
        #[arg(long, default_value_t = 4173)]
        port: u16,
        #[arg(default_value = ".")]
        path: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Command::Settings) => {
            settings::run()?;
            return Ok(());
        }
        Some(Command::SetKey { key }) => {
            let key = match key {
                Some(k) => k,
                None => rpassword::prompt_password("Kimi API key: ")?,
            };
            if key.trim().is_empty() {
                return Err(anyhow!("빈 키는 저장할 수 없습니다"));
            }
            let mut cfg = config::load()?;
            cfg.api_key = Some(key.trim().to_string());
            config::save(&cfg)?;
            println!("{}", "✔ API 키 저장됨".green());
            return Ok(());
        }
        Some(Command::Config) => {
            let cfg = config::load()?;
            let key_masked = cfg
                .api_key
                .as_deref()
                .map(|k| format!("{}…({} 자)", &k[..k.len().min(6)], k.len()))
                .unwrap_or_else(|| "(없음)".into());
            println!("model:    {}", config::resolve_model(&cfg));
            println!("api_key:  {}", key_masked);
            println!(
                "base_url: {}",
                cfg.base_url.as_deref().unwrap_or("https://api.moonshot.ai/v1")
            );
            return Ok(());
        }
        Some(Command::SetModel { model }) => {
            let mut cfg = config::load()?;
            cfg.model = Some(model.clone());
            config::save(&cfg)?;
            println!("{} {}", "✔ 모델 변경:".green(), model);
            return Ok(());
        }
        Some(Command::Preview { port, path }) => {
            let root = std::path::PathBuf::from(&path);
            let url = preview::start(root, port).await?;
            println!("{} {}", "▶ preview:".green(), url);
            let _ = open_browser(&url);
            println!("{}", "(Ctrl+C 로 종료)".dimmed());
            tokio::signal::ctrl_c().await.ok();
            return Ok(());
        }
        None => {}
    }

    let prompt = cli.prompt.join(" ");
    if prompt.trim().is_empty() {
        repl().await
    } else {
        one_shot(&prompt).await
    }
}

async fn one_shot(user_prompt: &str) -> Result<()> {
    let cfg = ensure_config().await?;
    let api_key = config::resolve_api_key(&cfg).unwrap();
    let model = config::resolve_model(&cfg);
    let client = KimiClient::new(api_key, model, cfg.base_url.clone());
    let tools_schema = tools::tool_schemas();
    let shared = state::new_state();

    let mut messages: Vec<Message> = vec![
        Message {
            role: "system".to_string(),
            content: Some(prompt::SYSTEM_PROMPT.to_string()),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        },
        Message {
            role: "user".to_string(),
            content: Some(user_prompt.to_string()),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        },
    ];

    agent_turn(&client, &tools_schema, &mut messages, &shared).await
}

async fn ensure_config() -> Result<config::Config> {
    let mut cfg = config::load()?;
    if config::resolve_api_key(&cfg).is_none() {
        println!("{}", "API 키가 없습니다 — 설정 화면을 엽니다.".yellow());
        cfg = settings::run()?;
    }
    if config::resolve_api_key(&cfg).is_none() {
        return Err(anyhow!("API 키 없이 계속할 수 없습니다."));
    }
    Ok(cfg)
}

async fn repl() -> Result<()> {
    let cfg = ensure_config().await?;
    let api_key = config::resolve_api_key(&cfg).unwrap();
    let model = config::resolve_model(&cfg);
    let client = KimiClient::new(api_key, model.clone(), cfg.base_url.clone());
    let tools_schema = tools::tool_schemas();
    let shared = state::new_state();

    println!("{}", "키미 코드 디자인".bold().cyan());
    println!("{}", format!("model: {}", model).dimmed());
    println!(
        "{}",
        "명령: /exit, /clear, /cwd, /settings, /preview, /todos, /help".dimmed()
    );
    println!();

    let mut messages: Vec<Message> = vec![Message {
        role: "system".to_string(),
        content: Some(prompt::SYSTEM_PROMPT.to_string()),
        tool_calls: None,
        tool_call_id: None,
        name: None,
    }];

    let mut rl = DefaultEditor::new()?;
    let history_path = dirs::home_dir().map(|d| d.join(".kimi-code").join("history.txt"));
    if let Some(ref p) = history_path {
        let _ = rl.load_history(p);
    }

    loop {
        let prompt_str = format!("{} ", "›".cyan().bold());
        let line = match rl.readline(&prompt_str) {
            Ok(l) => l,
            Err(ReadlineError::Interrupted) | Err(ReadlineError::Eof) => {
                println!("{}", "bye".dimmed());
                break;
            }
            Err(e) => return Err(e.into()),
        };

        let input = line.trim();
        if input.is_empty() {
            continue;
        }

        let _ = rl.add_history_entry(input);

        if let Some(cmd) = input.strip_prefix('/') {
            match cmd {
                "exit" | "quit" => break,
                "clear" => {
                    messages.truncate(1);
                    println!("{}", "✔ 대화 초기화".green());
                    continue;
                }
                "cwd" => {
                    println!("{}", std::env::current_dir()?.display());
                    continue;
                }
                "settings" => {
                    settings::run()?;
                    continue;
                }
                "preview" => {
                    let url = preview::start(std::env::current_dir()?, 4173).await?;
                    shared.write().await.preview_url = Some(url.clone());
                    println!("{} {}", "▶".green(), url);
                    let _ = open_browser(&url);
                    continue;
                }
                "todos" => {
                    state::render_todos(&shared.read().await.todos);
                    continue;
                }
                "help" => {
                    println!(
                        "{}",
                        "/exit  /clear  /cwd  /settings  /preview  /todos  /help".dimmed()
                    );
                    continue;
                }
                other => {
                    println!("{} {}", "알 수 없는 명령:".red(), other);
                    continue;
                }
            }
        }

        messages.push(Message {
            role: "user".to_string(),
            content: Some(input.to_string()),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        });

        if let Err(e) = agent_turn(&client, &tools_schema, &mut messages, &shared).await {
            println!("{} {}", "에러:".red(), e);
            messages.pop();
        }
    }

    if let Some(ref p) = history_path {
        let _ = rl.save_history(p);
    }
    Ok(())
}

async fn agent_turn(
    client: &KimiClient,
    tools_schema: &[serde_json::Value],
    messages: &mut Vec<Message>,
    state: &SharedState,
) -> Result<()> {
    loop {
        let spinner = spawn_spinner("생각 중…");
        let resp = client.chat(messages, tools_schema).await;
        spinner.stop();
        let assistant = resp?;

        if let Some(text) = &assistant.content {
            if !text.trim().is_empty() {
                println!("{}", text);
            }
        }

        let tool_calls = assistant.tool_calls.clone();
        messages.push(assistant);

        let Some(calls) = tool_calls else {
            return Ok(());
        };
        if calls.is_empty() {
            return Ok(());
        }

        for call in calls {
            let args: serde_json::Value =
                serde_json::from_str(&call.function.arguments).unwrap_or(serde_json::json!({}));
            let preview = summarize_tool(&call.function.name, &args);
            println!("{} {}", "⚙".yellow(), preview.dimmed());

            let result = tools::execute(&call.function.name, &args, state)
                .await
                .unwrap_or_else(|e| format!("ERROR: {}", e));

            let truncated = if result.len() > 8000 {
                format!("{}\n…[truncated {} bytes]", &result[..8000], result.len() - 8000)
            } else {
                result
            };

            messages.push(Message {
                role: "tool".to_string(),
                content: Some(truncated),
                tool_calls: None,
                tool_call_id: Some(call.id.clone()),
                name: Some(call.function.name.clone()),
            });
        }
    }
}

fn summarize_tool(name: &str, args: &serde_json::Value) -> String {
    match name {
        "read_file" | "write_file" | "edit_file" | "list_files" | "open_preview"
        | "image_metadata" | "view_image" | "mkdir" => {
            format!("{}({})", name, args["path"].as_str().unwrap_or(""))
        }
        "grep" => format!("grep({:?})", args["pattern"].as_str().unwrap_or("")),
        "run_bash" => {
            let cmd = args["command"].as_str().unwrap_or("");
            let short = if cmd.len() > 60 { &cmd[..60] } else { cmd };
            format!("run_bash({})", short)
        }
        "copy_files" => {
            let count = args["files"].as_array().map(|a| a.len()).unwrap_or(0);
            format!("copy_files({})", count)
        }
        "delete_file" => {
            let count = args["paths"].as_array().map(|a| a.len()).unwrap_or(0);
            format!("delete_file({})", count)
        }
        "copy_starter_component" => {
            format!("starter({})", args["kind"].as_str().unwrap_or(""))
        }
        "start_preview_server" => "preview_server".into(),
        "ask_questions" => format!("ask({})", args["title"].as_str().unwrap_or("")),
        "update_todos" => {
            let count = args["todos"].as_array().map(|a| a.len()).unwrap_or(0);
            format!("todos({})", count)
        }
        "web_fetch" => format!("fetch({})", args["url"].as_str().unwrap_or("")),
        "super_inline_html" => format!(
            "inline({} -> {})",
            args["input_path"].as_str().unwrap_or(""),
            args["output_path"].as_str().unwrap_or("")
        ),
        _ => name.to_string(),
    }
}

fn open_browser(target: &str) -> Result<()> {
    use std::process::Command;
    #[cfg(target_os = "macos")]
    Command::new("open").arg(target).spawn()?;
    #[cfg(target_os = "linux")]
    Command::new("xdg-open").arg(target).spawn()?;
    #[cfg(target_os = "windows")]
    Command::new("cmd").args(["/C", "start", target]).spawn()?;
    Ok(())
}

struct SpinnerHandle {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl SpinnerHandle {
    fn stop(mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
        print!("\r\x1b[2K");
        use std::io::Write;
        let _ = std::io::stdout().flush();
    }
}

fn spawn_spinner(label: &str) -> SpinnerHandle {
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_c = stop.clone();
    let label = label.to_string();
    let handle = std::thread::spawn(move || {
        let frames = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
        let mut i = 0;
        use std::io::Write;
        while !stop_c.load(std::sync::atomic::Ordering::SeqCst) {
            print!("\r{} {}", frames[i % frames.len()], label);
            let _ = std::io::stdout().flush();
            std::thread::sleep(std::time::Duration::from_millis(80));
            i += 1;
        }
    });
    SpinnerHandle {
        stop,
        handle: Some(handle),
    }
}
