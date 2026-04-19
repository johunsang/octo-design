use anyhow::Result;
use colored::Colorize;
use rustyline::DefaultEditor;
use serde_json::{json, Value};

pub fn run(title: &str, questions: &[Value]) -> Result<String> {
    let mut rl = DefaultEditor::new()?;
    println!();
    println!("{}", format!("❓ {}", title).bold().cyan());
    println!("{}", "─".repeat(50).dimmed());

    let mut answers = serde_json::Map::new();

    for (idx, q) in questions.iter().enumerate() {
        let id = q["id"].as_str().unwrap_or(&format!("q{}", idx)).to_string();
        let qtitle = q["title"].as_str().unwrap_or("");
        let subtitle = q["subtitle"].as_str();
        let kind = q["kind"].as_str().unwrap_or("freeform");

        println!();
        println!("{} {}", format!("[{}/{}]", idx + 1, questions.len()).dimmed(), qtitle.bold());
        if let Some(s) = subtitle {
            println!("   {}", s.dimmed());
        }

        let answer = match kind {
            "text-options" => text_options(&mut rl, q)?,
            "slider" => slider(&mut rl, q)?,
            "file" => freeform(&mut rl, "파일 경로: ")?,
            _ => freeform(&mut rl, "> ")?,
        };
        answers.insert(id, answer);
    }

    println!("{}", "─".repeat(50).dimmed());
    Ok(Value::Object(answers).to_string())
}

fn text_options(rl: &mut DefaultEditor, q: &Value) -> Result<Value> {
    let empty: Vec<Value> = vec![];
    let options = q["options"].as_array().unwrap_or(&empty);
    let multi = q["multi"].as_bool().unwrap_or(false);
    for (i, opt) in options.iter().enumerate() {
        println!("   {} {}", format!("{}.", i + 1).cyan(), opt.as_str().unwrap_or(""));
    }
    let prompt = if multi {
        "번호 (쉼표 구분, 'other'=직접입력): "
    } else {
        "번호 선택 ('other'=직접입력): "
    };
    let line = rl.readline(prompt)?;
    let line = line.trim();

    if line.eq_ignore_ascii_case("other") {
        let custom = freeform(rl, "직접 입력: ")?;
        return Ok(custom);
    }

    let picks: Vec<String> = line
        .split(',')
        .filter_map(|s| s.trim().parse::<usize>().ok())
        .filter(|n| *n >= 1 && *n <= options.len())
        .map(|n| options[n - 1].as_str().unwrap_or("").to_string())
        .collect();

    if multi {
        Ok(json!(picks))
    } else {
        Ok(json!(picks.first().cloned().unwrap_or_default()))
    }
}

fn slider(rl: &mut DefaultEditor, q: &Value) -> Result<Value> {
    let min = q["min"].as_f64().unwrap_or(0.0);
    let max = q["max"].as_f64().unwrap_or(100.0);
    let default = q["default"].as_f64().unwrap_or((min + max) / 2.0);
    let prompt = format!("숫자 ({}~{}, Enter={}): ", min, max, default);
    let line = rl.readline(&prompt)?;
    let v: f64 = line.trim().parse().unwrap_or(default);
    Ok(json!(v.clamp(min, max)))
}

fn freeform(rl: &mut DefaultEditor, prompt: &str) -> Result<Value> {
    let line = rl.readline(prompt)?;
    Ok(json!(line.trim()))
}
