use anyhow::{anyhow, Result};
use std::process::Command;

pub fn has_gh() -> bool {
    Command::new("gh")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn parse_url(url: &str) -> Result<(String, String, Option<String>, Option<String>)> {
    // github.com/OWNER/REPO[/tree|blob/REF/PATH]
    let stripped = url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .trim_start_matches("github.com/");
    let parts: Vec<&str> = stripped.split('/').collect();
    if parts.len() < 2 {
        return Err(anyhow!("expected github.com/OWNER/REPO[...]"));
    }
    let owner = parts[0].to_string();
    let repo = parts[1].to_string();
    let (reference, path) = if parts.len() >= 4 && (parts[2] == "tree" || parts[2] == "blob") {
        (Some(parts[3].to_string()), Some(parts[4..].join("/")))
    } else {
        (None, None)
    };
    Ok((owner, repo, reference, path))
}

pub fn list_tree(owner: &str, repo: &str, reference: Option<&str>, path_prefix: Option<&str>) -> Result<String> {
    if !has_gh() {
        return Err(anyhow!("'gh' CLI not found. Install: brew install gh"));
    }
    let r = reference.unwrap_or("HEAD");
    let api = format!("repos/{}/{}/git/trees/{}?recursive=1", owner, repo, r);
    let output = Command::new("gh").args(["api", &api]).output()?;
    if !output.status.success() {
        return Err(anyhow!(
            "gh api failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let body = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&body)?;
    let mut lines = Vec::new();
    if let Some(tree) = json["tree"].as_array() {
        for entry in tree {
            let p = entry["path"].as_str().unwrap_or("");
            let t = entry["type"].as_str().unwrap_or("");
            if let Some(prefix) = path_prefix {
                if !prefix.is_empty() && !p.starts_with(prefix) {
                    continue;
                }
            }
            lines.push(format!("{}\t{}", t, p));
        }
    }
    Ok(lines.join("\n"))
}

pub fn read_file(owner: &str, repo: &str, reference: Option<&str>, path: &str) -> Result<String> {
    if !has_gh() {
        return Err(anyhow!("'gh' CLI not found"));
    }
    let r = reference.unwrap_or("HEAD");
    let api = format!("repos/{}/{}/contents/{}?ref={}", owner, repo, path, r);
    let output = Command::new("gh")
        .args(["api", &api, "-H", "Accept: application/vnd.github.raw"])
        .output()?;
    if !output.status.success() {
        return Err(anyhow!(
            "gh api failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

pub fn import_files(
    owner: &str,
    repo: &str,
    reference: Option<&str>,
    paths: &[String],
    dest_dir: &std::path::Path,
) -> Result<Vec<String>> {
    std::fs::create_dir_all(dest_dir)?;
    let mut imported = Vec::new();
    for p in paths {
        let content = read_file(owner, repo, reference, p)?;
        let filename = std::path::Path::new(p)
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or_else(|| "imported".into());
        let target = dest_dir.join(&filename);
        std::fs::write(&target, content)?;
        imported.push(target.display().to_string());
    }
    Ok(imported)
}
