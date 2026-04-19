use anyhow::Result;
use colored::Colorize;
use rustyline::DefaultEditor;

use crate::config::{self, Config};

pub fn run() -> Result<Config> {
    let mut cfg = config::load()?;
    let mut rl = DefaultEditor::new()?;

    loop {
        print_screen(&cfg);

        let choice = rl.readline(&format!("{} ", "선택>".cyan().bold()))?;
        match choice.trim() {
            "1" => {
                let key = rpassword::prompt_password("Kimi API key (입력 시 숨김): ")?;
                if !key.trim().is_empty() {
                    cfg.api_key = Some(key.trim().to_string());
                    config::save(&cfg)?;
                    println!("{}", "✔ API 키 저장됨".green());
                } else {
                    println!("{}", "(빈 값 — 변경 없음)".dimmed());
                }
            }
            "2" => {
                let current = config::resolve_model(&cfg);
                let line = rl.readline(&format!("모델 (Enter = 유지, 현재 {}): ", current))?;
                let v = line.trim();
                if !v.is_empty() {
                    cfg.model = Some(v.to_string());
                    config::save(&cfg)?;
                    println!("{} {}", "✔ 모델 저장됨:".green(), v);
                }
            }
            "3" => {
                let current = cfg
                    .base_url
                    .clone()
                    .unwrap_or_else(|| "https://api.moonshot.ai/v1".into());
                let line = rl.readline(&format!("base_url (Enter = 유지, 현재 {}): ", current))?;
                let v = line.trim();
                if !v.is_empty() {
                    cfg.base_url = Some(v.to_string());
                    config::save(&cfg)?;
                    println!("{} {}", "✔ base_url 저장됨:".green(), v);
                }
            }
            "4" => {
                cfg.api_key = None;
                config::save(&cfg)?;
                println!("{}", "✔ API 키 삭제됨".yellow());
            }
            "q" | "Q" | "" => return Ok(cfg),
            other => {
                println!("{} {}", "알 수 없는 선택:".red(), other);
            }
        }
        println!();
    }
}

fn print_screen(cfg: &Config) {
    let key_masked = cfg
        .api_key
        .as_deref()
        .map(|k| {
            let head = &k[..k.len().min(6)];
            format!("{}…({} 자)", head, k.len())
        })
        .unwrap_or_else(|| "(없음)".dimmed().to_string());

    let model = config::resolve_model(cfg);
    let base_url = cfg
        .base_url
        .clone()
        .unwrap_or_else(|| "https://api.moonshot.ai/v1".into());

    println!();
    println!("{}", "┌────────────────────────────────────────────┐".cyan());
    println!("{}", "│             키미 코드 디자인 설정          │".cyan().bold());
    println!("{}", "├────────────────────────────────────────────┤".cyan());
    println!("{} {:<10} {}", "│".cyan(), "API 키".bold(), key_masked);
    println!("{} {:<10} {}", "│".cyan(), "모델".bold(), model);
    println!("{} {:<10} {}", "│".cyan(), "base_url".bold(), base_url);
    println!("{}", "├────────────────────────────────────────────┤".cyan());
    println!("{} 1) API 키 입력", "│".cyan());
    println!("{} 2) 모델 변경", "│".cyan());
    println!("{} 3) base_url 변경", "│".cyan());
    println!("{} 4) API 키 삭제", "│".cyan());
    println!("{} q) 나가기 (Enter)", "│".cyan());
    println!("{}", "└────────────────────────────────────────────┘".cyan());
}
