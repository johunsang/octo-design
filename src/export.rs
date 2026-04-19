use anyhow::{anyhow, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

// Try to find a Chrome / Chromium binary on the system.
fn find_chrome() -> Option<PathBuf> {
    let candidates: &[&str] = if cfg!(target_os = "macos") {
        &[
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "/Applications/Chromium.app/Contents/MacOS/Chromium",
            "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
            "/Applications/Arc.app/Contents/MacOS/Arc",
        ]
    } else if cfg!(target_os = "linux") {
        &[
            "google-chrome",
            "chromium",
            "chromium-browser",
            "/usr/bin/google-chrome",
            "/usr/bin/chromium",
        ]
    } else {
        &[
            "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
            "C:\\Program Files (x86)\\Google\\Chrome\\Application\\chrome.exe",
        ]
    };
    for c in candidates {
        let p = PathBuf::from(c);
        if p.exists() {
            return Some(p);
        }
        if let Ok(output) = Command::new("which").arg(c).output() {
            if output.status.success() {
                let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !path.is_empty() {
                    return Some(PathBuf::from(path));
                }
            }
        }
    }
    None
}

pub fn screenshot_url(url: &str, output: &Path, width: u32, height: u32) -> Result<()> {
    let chrome = find_chrome().ok_or_else(|| anyhow!("Chrome/Chromium not found"))?;
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let status = Command::new(&chrome)
        .args([
            "--headless=new",
            "--disable-gpu",
            "--no-sandbox",
            "--hide-scrollbars",
            "--virtual-time-budget=5000",
            &format!("--window-size={},{}", width, height),
            &format!("--screenshot={}", output.display()),
            url,
        ])
        .status()?;
    if !status.success() {
        return Err(anyhow!("Chrome URL screenshot failed"));
    }
    Ok(())
}

pub fn screenshot(input: &Path, output: &Path, width: u32, height: u32) -> Result<()> {
    let chrome = find_chrome().ok_or_else(|| {
        anyhow!("Chrome/Chromium not found. Install Chrome or pass a path manually.")
    })?;

    let abs_input = std::fs::canonicalize(input)?;
    let file_url = format!("file://{}", abs_input.display());

    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let status = Command::new(&chrome)
        .args([
            "--headless=new",
            "--disable-gpu",
            "--no-sandbox",
            "--hide-scrollbars",
            &format!("--window-size={},{}", width, height),
            &format!("--screenshot={}", output.display()),
            &file_url,
        ])
        .status()?;

    if !status.success() {
        return Err(anyhow!("Chrome screenshot failed"));
    }
    Ok(())
}

pub fn print_pdf(input: &Path, output: &Path) -> Result<()> {
    let chrome = find_chrome().ok_or_else(|| anyhow!("Chrome/Chromium not found"))?;

    let abs_input = std::fs::canonicalize(input)?;
    let file_url = format!("file://{}", abs_input.display());

    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let status = Command::new(&chrome)
        .args([
            "--headless=new",
            "--disable-gpu",
            "--no-sandbox",
            "--no-pdf-header-footer",
            &format!("--print-to-pdf={}", output.display()),
            &file_url,
        ])
        .status()?;

    if !status.success() {
        return Err(anyhow!("Chrome PDF export failed"));
    }
    Ok(())
}
