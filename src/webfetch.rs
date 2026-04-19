use anyhow::Result;

pub async fn fetch(url: &str) -> Result<String> {
    let client = reqwest::Client::builder()
        .user_agent("kimi-design/0.1")
        .timeout(std::time::Duration::from_secs(30))
        .build()?;
    let resp = client.get(url).send().await?;
    let status = resp.status();
    let ctype = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let body = resp.text().await?;

    if ctype.contains("html") {
        Ok(format!(
            "URL: {}\nstatus: {}\ncontent-type: {}\n\n{}",
            url,
            status,
            ctype,
            extract_text(&body)
        ))
    } else {
        let truncated = if body.len() > 20_000 {
            format!("{}\n…[truncated {} bytes]", &body[..20_000], body.len() - 20_000)
        } else {
            body
        };
        Ok(format!(
            "URL: {}\nstatus: {}\ncontent-type: {}\n\n{}",
            url, status, ctype, truncated
        ))
    }
}

fn extract_text(html: &str) -> String {
    let script_re = regex::Regex::new(r"(?is)<script[^>]*>.*?</script>").unwrap();
    let style_re = regex::Regex::new(r"(?is)<style[^>]*>.*?</style>").unwrap();
    let tag_re = regex::Regex::new(r"<[^>]+>").unwrap();
    let ws_re = regex::Regex::new(r"\s+").unwrap();

    let no_script = script_re.replace_all(html, "");
    let no_style = style_re.replace_all(&no_script, "");
    let no_tags = tag_re.replace_all(&no_style, " ");
    let decoded = html_escape::decode_html_entities(&no_tags);
    let collapsed = ws_re.replace_all(&decoded, " ");
    let trimmed = collapsed.trim().to_string();

    if trimmed.len() > 20_000 {
        format!("{}\n…[truncated {} bytes]", &trimmed[..20_000], trimmed.len() - 20_000)
    } else {
        trimmed
    }
}
