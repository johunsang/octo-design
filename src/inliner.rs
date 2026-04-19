use anyhow::Result;
use std::path::{Path, PathBuf};

// Inline referenced local CSS / JS / images into a single self-contained HTML file.
// Best-effort: only rewrites relative paths; remote URLs untouched. Handles:
//   <link rel="stylesheet" href="...">
//   <script src="..."></script>
//   <img src="...">
//   url(...) inside CSS

pub fn inline(input: &Path, output: &Path) -> Result<()> {
    let base = input
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    let html = std::fs::read_to_string(input)?;
    let mut out = html.clone();

    let link_re = regex::Regex::new(r#"(?i)<link[^>]*rel=["']stylesheet["'][^>]*href=["']([^"']+)["'][^>]*/?>"#)?;
    out = replace_all(&link_re, &out, |href| {
        if is_remote(href) {
            None
        } else {
            let path = base.join(href);
            std::fs::read_to_string(&path)
                .ok()
                .map(|css| format!("<style>\n{}\n</style>", inline_css_urls(&css, path.parent().unwrap_or(&base))))
        }
    });

    let script_re = regex::Regex::new(r#"(?is)<script([^>]*)src=["']([^"']+)["']([^>]*)></script>"#)?;
    out = replace_all_with_caps(&script_re, &out, |caps| {
        let src = caps.get(2)?.as_str();
        if is_remote(src) {
            return None;
        }
        let attrs_pre = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let attrs_post = caps.get(3).map(|m| m.as_str()).unwrap_or("");
        let path = base.join(src);
        let body = std::fs::read_to_string(&path).ok()?;
        Some(format!("<script{}{}>\n{}\n</script>", attrs_pre, attrs_post, body))
    });

    let img_re = regex::Regex::new(r#"(?i)<img([^>]*)src=["']([^"']+)["']([^>]*)/?>"#)?;
    out = replace_all_with_caps(&img_re, &out, |caps| {
        let src = caps.get(2)?.as_str();
        if is_remote(src) || src.starts_with("data:") {
            return None;
        }
        let attrs_pre = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let attrs_post = caps.get(3).map(|m| m.as_str()).unwrap_or("");
        let path = base.join(src);
        let bytes = std::fs::read(&path).ok()?;
        let mime = guess_mime(&path);
        use base64::Engine;
        let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
        Some(format!(
            "<img{}src=\"data:{};base64,{}\"{}/>",
            attrs_pre, mime, b64, attrs_post
        ))
    });

    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(output, out)?;
    Ok(())
}

fn is_remote(url: &str) -> bool {
    url.starts_with("http://")
        || url.starts_with("https://")
        || url.starts_with("//")
        || url.starts_with("data:")
}

fn inline_css_urls(css: &str, base: &Path) -> String {
    let url_re = regex::Regex::new(r#"url\(\s*["']?([^"')]+)["']?\s*\)"#).unwrap();
    replace_all(&url_re, css, |url| {
        if is_remote(url) {
            return None;
        }
        let path = base.join(url);
        let bytes = std::fs::read(&path).ok()?;
        let mime = guess_mime(&path);
        use base64::Engine;
        let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
        Some(format!("url(\"data:{};base64,{}\")", mime, b64))
    })
}

fn guess_mime(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "css" => "text/css",
        "js" => "application/javascript",
        _ => "application/octet-stream",
    }
}

fn replace_all<F: Fn(&str) -> Option<String>>(re: &regex::Regex, text: &str, replace: F) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for m in re.captures_iter(text) {
        let whole = m.get(0).unwrap();
        let target = m.get(1).map(|x| x.as_str()).unwrap_or("");
        out.push_str(&text[last..whole.start()]);
        match replace(target) {
            Some(replacement) => out.push_str(&replacement),
            None => out.push_str(whole.as_str()),
        }
        last = whole.end();
    }
    out.push_str(&text[last..]);
    out
}

fn replace_all_with_caps<F: Fn(&regex::Captures) -> Option<String>>(
    re: &regex::Regex,
    text: &str,
    replace: F,
) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for caps in re.captures_iter(text) {
        let whole = caps.get(0).unwrap();
        out.push_str(&text[last..whole.start()]);
        match replace(&caps) {
            Some(replacement) => out.push_str(&replacement),
            None => out.push_str(whole.as_str()),
        }
        last = whole.end();
    }
    out.push_str(&text[last..]);
    out
}
