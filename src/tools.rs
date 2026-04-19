use anyhow::{anyhow, Result};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::starters;
use crate::state::SharedState;

pub fn tool_schemas() -> Vec<Value> {
    vec![
        schema("read_file", "Read a file from the filesystem. Returns text contents.", json!({
            "type": "object",
            "properties": {"path": {"type": "string"}},
            "required": ["path"]
        })),
        schema("write_file", "Write content to a file (creates parent dirs, overwrites).", json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "content": {"type": "string"}
            },
            "required": ["path", "content"]
        })),
        schema("edit_file", "Replace exact old_string with new_string in a file. old_string must appear exactly once.", json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "old_string": {"type": "string"},
                "new_string": {"type": "string"}
            },
            "required": ["path", "old_string", "new_string"]
        })),
        schema("list_files", "List files in a directory. Pass empty string for current dir.", json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "depth": {"type": "integer", "description": "1=direct children (default)"}
            },
            "required": ["path"]
        })),
        schema("grep", "Recursive regex search across files. Returns file:line:text matches.", json!({
            "type": "object",
            "properties": {
                "pattern": {"type": "string"},
                "path": {"type": "string"}
            },
            "required": ["pattern"]
        })),
        schema("copy_files", "Copy one or more files/folders. Pass array of {src, dest}.", json!({
            "type": "object",
            "properties": {
                "files": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "src": {"type": "string"},
                            "dest": {"type": "string"}
                        },
                        "required": ["src", "dest"]
                    }
                }
            },
            "required": ["files"]
        })),
        schema("delete_file", "Delete one or more files or folders (recursive for dirs).", json!({
            "type": "object",
            "properties": {
                "paths": {"type": "array", "items": {"type": "string"}}
            },
            "required": ["paths"]
        })),
        schema("mkdir", "Create a directory (parents included).", json!({
            "type": "object",
            "properties": {"path": {"type": "string"}},
            "required": ["path"]
        })),
        schema("image_metadata", "Read image metadata: dimensions, format, transparency. Supports PNG/JPG/GIF/WebP/BMP.", json!({
            "type": "object",
            "properties": {"path": {"type": "string"}},
            "required": ["path"]
        })),
        schema("view_image", "Inspect an image — returns dimensions + byte size. (No vision on model side; metadata only.)", json!({
            "type": "object",
            "properties": {"path": {"type": "string"}},
            "required": ["path"]
        })),
        schema("run_bash", "Run a bash command. Returns stdout+stderr.", json!({
            "type": "object",
            "properties": {"command": {"type": "string"}},
            "required": ["command"]
        })),
        schema("open_preview", "Open an HTML file in the user's default browser.", json!({
            "type": "object",
            "properties": {"path": {"type": "string"}},
            "required": ["path"]
        })),
        schema("start_preview_server", "Start a local HTTP preview server with live-reload on file changes. Returns the URL.", json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "Root dir to serve (default: cwd)"},
                "port": {"type": "integer", "description": "Port (default: 4173)"}
            }
        })),
        schema("copy_starter_component", "Copy a starter component file (React/JS scaffold). kinds: deck_stage.js, design_canvas.jsx, ios_frame.jsx, android_frame.jsx, macos_window.jsx, browser_window.jsx, animations.jsx", json!({
            "type": "object",
            "properties": {
                "kind": {"type": "string"},
                "directory": {"type": "string", "description": "Target dir (default: cwd)"}
            },
            "required": ["kind"]
        })),
        schema("ask_questions", "Present a structured question form to the user. Use at the start of new/ambiguous work to collect preferences (variations, tone, design system, etc). Returns the user's answers. Questions: array of {id, title, kind, options?, multi?}. kind = 'text-options' | 'freeform' | 'slider' | 'file'. Always include 'Decide for me' and 'Explore options' in text-options.", json!({
            "type": "object",
            "properties": {
                "title": {"type": "string"},
                "questions": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "id": {"type": "string"},
                            "title": {"type": "string"},
                            "subtitle": {"type": "string"},
                            "kind": {"type": "string"},
                            "options": {"type": "array", "items": {"type": "string"}},
                            "multi": {"type": "boolean"},
                            "min": {"type": "number"},
                            "max": {"type": "number"},
                            "step": {"type": "number"},
                            "default": {"type": "number"}
                        },
                        "required": ["id", "title", "kind"]
                    }
                }
            },
            "required": ["title", "questions"]
        })),
        schema("update_todos", "Replace the current todo list with this new list. Use to plan multi-step work. Each todo: {name, completed}.", json!({
            "type": "object",
            "properties": {
                "todos": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "name": {"type": "string"},
                            "completed": {"type": "boolean"}
                        },
                        "required": ["name", "completed"]
                    }
                }
            },
            "required": ["todos"]
        })),
        schema("web_fetch", "Fetch a URL and return extracted text content (not HTML).", json!({
            "type": "object",
            "properties": {"url": {"type": "string"}},
            "required": ["url"]
        })),
        schema("super_inline_html", "Inline all referenced assets (CSS/JS/images/fonts) into a single self-contained HTML file.", json!({
            "type": "object",
            "properties": {
                "input_path": {"type": "string"},
                "output_path": {"type": "string"}
            },
            "required": ["input_path", "output_path"]
        })),
        schema("screenshot", "Capture a PNG screenshot of an HTML file (via headless Chrome).", json!({
            "type": "object",
            "properties": {
                "input_path": {"type": "string"},
                "output_path": {"type": "string"},
                "width": {"type": "integer", "description": "default 1280"},
                "height": {"type": "integer", "description": "default 800"}
            },
            "required": ["input_path", "output_path"]
        })),
        schema("save_pdf", "Export an HTML file to PDF via headless Chrome.", json!({
            "type": "object",
            "properties": {
                "input_path": {"type": "string"},
                "output_path": {"type": "string"}
            },
            "required": ["input_path", "output_path"]
        })),
        schema("github_list_tree", "List files in a GitHub repository tree. Requires `gh` CLI.", json!({
            "type": "object",
            "properties": {
                "url": {"type": "string", "description": "github.com/owner/repo[/tree/ref/path] URL"}
            },
            "required": ["url"]
        })),
        schema("github_read_file", "Read a single file from a GitHub repo. Requires `gh` CLI.", json!({
            "type": "object",
            "properties": {
                "url": {"type": "string", "description": "github.com/owner/repo/blob/ref/path URL"}
            },
            "required": ["url"]
        })),
        schema("github_import_files", "Import multiple files from a GitHub repo into a local directory. Requires `gh` CLI.", json!({
            "type": "object",
            "properties": {
                "owner": {"type": "string"},
                "repo": {"type": "string"},
                "reference": {"type": "string"},
                "paths": {"type": "array", "items": {"type": "string"}},
                "dest_dir": {"type": "string"}
            },
            "required": ["owner", "repo", "paths", "dest_dir"]
        })),
        schema("gen_pptx", "Build a PPTX from screenshot images (one slide per image). Use `screenshot` first to capture each slide.", json!({
            "type": "object",
            "properties": {
                "images": {"type": "array", "items": {"type": "string"}, "description": "PNG/JPG paths in order"},
                "output_path": {"type": "string"},
                "slide_width_px": {"type": "integer", "description": "default 1920"},
                "slide_height_px": {"type": "integer", "description": "default 1080"}
            },
            "required": ["images", "output_path"]
        })),
    ]
}

fn schema(name: &str, description: &str, parameters: Value) -> Value {
    json!({
        "type": "function",
        "function": {
            "name": name,
            "description": description,
            "parameters": parameters,
        }
    })
}

fn resolve(path: &str) -> PathBuf {
    let p = Path::new(path);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(p)
    }
}

pub async fn execute(name: &str, args: &Value, state: &SharedState) -> Result<String> {
    match name {
        "read_file" => {
            let path = args["path"].as_str().ok_or_else(|| anyhow!("missing path"))?;
            Ok(std::fs::read_to_string(resolve(path))?)
        }
        "write_file" => {
            let path = args["path"].as_str().ok_or_else(|| anyhow!("missing path"))?;
            let content = args["content"].as_str().ok_or_else(|| anyhow!("missing content"))?;
            let target = resolve(path);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&target, content)?;
            Ok(format!("wrote {} bytes to {}", content.len(), path))
        }
        "edit_file" => {
            let path = args["path"].as_str().ok_or_else(|| anyhow!("missing path"))?;
            let old = args["old_string"].as_str().ok_or_else(|| anyhow!("missing old_string"))?;
            let new = args["new_string"].as_str().ok_or_else(|| anyhow!("missing new_string"))?;
            let target = resolve(path);
            let content = std::fs::read_to_string(&target)?;
            let occurrences = content.matches(old).count();
            if occurrences == 0 {
                return Err(anyhow!("old_string not found in {}", path));
            }
            if occurrences > 1 {
                return Err(anyhow!("old_string appears {} times; make it unique", occurrences));
            }
            let updated = content.replacen(old, new, 1);
            std::fs::write(&target, updated)?;
            Ok(format!("edited {}", path))
        }
        "list_files" => {
            let path = args["path"].as_str().unwrap_or("");
            let depth = args["depth"].as_u64().unwrap_or(1) as usize;
            let target = if path.is_empty() {
                std::env::current_dir()?
            } else {
                resolve(path)
            };
            let mut out = String::new();
            list_recursive(&target, depth, 0, &mut out)?;
            Ok(out)
        }
        "grep" => {
            let pattern = args["pattern"].as_str().ok_or_else(|| anyhow!("missing pattern"))?;
            let scope = args["path"].as_str().unwrap_or(".");
            let re = regex::Regex::new(pattern)?;
            let mut out = String::new();
            walk(&resolve(scope), &re, &mut out, 0)?;
            if out.is_empty() {
                Ok("(no matches)".into())
            } else {
                Ok(out)
            }
        }
        "copy_files" => {
            let files = args["files"]
                .as_array()
                .ok_or_else(|| anyhow!("files must be an array"))?;
            let mut log = Vec::new();
            for op in files {
                let src = op["src"].as_str().ok_or_else(|| anyhow!("missing src"))?;
                let dest = op["dest"].as_str().ok_or_else(|| anyhow!("missing dest"))?;
                copy_any(&resolve(src), &resolve(dest))?;
                log.push(format!("{} -> {}", src, dest));
            }
            Ok(log.join("\n"))
        }
        "delete_file" => {
            let paths = args["paths"]
                .as_array()
                .ok_or_else(|| anyhow!("paths must be an array"))?;
            let mut log = Vec::new();
            for p in paths {
                let s = p.as_str().ok_or_else(|| anyhow!("path must be string"))?;
                let target = resolve(s);
                if target.is_dir() {
                    std::fs::remove_dir_all(&target)?;
                } else {
                    std::fs::remove_file(&target)?;
                }
                log.push(format!("deleted {}", s));
            }
            Ok(log.join("\n"))
        }
        "mkdir" => {
            let path = args["path"].as_str().ok_or_else(|| anyhow!("missing path"))?;
            std::fs::create_dir_all(resolve(path))?;
            Ok(format!("created {}", path))
        }
        "image_metadata" | "view_image" => {
            let path = args["path"].as_str().ok_or_else(|| anyhow!("missing path"))?;
            let target = resolve(path);
            let bytes = std::fs::metadata(&target)?.len();
            match image::ImageReader::open(&target)?.with_guessed_format()?.decode() {
                Ok(img) => {
                    let (w, h) = (img.width(), img.height());
                    let color = format!("{:?}", img.color());
                    Ok(format!(
                        "path: {}\nsize: {} bytes\ndimensions: {}x{}\ncolor: {}",
                        path, bytes, w, h, color
                    ))
                }
                Err(_) => Ok(format!("path: {}\nsize: {} bytes\n(decode failed)", path, bytes)),
            }
        }
        "run_bash" => {
            let cmd = args["command"].as_str().ok_or_else(|| anyhow!("missing command"))?;
            let output = Command::new("bash").arg("-c").arg(cmd).output()?;
            let mut s = String::from_utf8_lossy(&output.stdout).to_string();
            let err = String::from_utf8_lossy(&output.stderr).to_string();
            if !err.is_empty() {
                s.push_str("\n[stderr]\n");
                s.push_str(&err);
            }
            Ok(s)
        }
        "open_preview" => {
            let path = args["path"].as_str().ok_or_else(|| anyhow!("missing path"))?;
            let target = resolve(path);
            let url_or_path = {
                let st = state.read().await;
                if let Some(url) = &st.preview_url {
                    format!("{}/{}", url.trim_end_matches('/'), path.trim_start_matches('/'))
                } else {
                    target.to_string_lossy().to_string()
                }
            };
            open_in_browser(&url_or_path)?;
            Ok(format!("opened {}", url_or_path))
        }
        "start_preview_server" => {
            let port = args["port"].as_u64().unwrap_or(4173) as u16;
            let path = args["path"].as_str().unwrap_or(".");
            let url = crate::preview::start(resolve(path), port).await?;
            state.write().await.preview_url = Some(url.clone());
            Ok(format!("preview server: {}", url))
        }
        "copy_starter_component" => {
            let kind = args["kind"].as_str().ok_or_else(|| anyhow!("missing kind"))?;
            let directory = args["directory"].as_str().unwrap_or(".");
            let (filename, content) = starters::get(kind)?;
            let target_dir = resolve(directory);
            std::fs::create_dir_all(&target_dir)?;
            let target = target_dir.join(filename);
            std::fs::write(&target, content)?;
            Ok(format!("copied {} to {}", filename, target.display()))
        }
        "ask_questions" => {
            let title = args["title"].as_str().unwrap_or("Questions");
            let questions = args["questions"].as_array().cloned().unwrap_or_default();
            crate::questions::run(title, &questions)
        }
        "update_todos" => {
            let todos = args["todos"].as_array().cloned().unwrap_or_default();
            let mut st = state.write().await;
            st.todos = todos
                .iter()
                .map(|t| crate::state::Todo {
                    name: t["name"].as_str().unwrap_or("").to_string(),
                    completed: t["completed"].as_bool().unwrap_or(false),
                })
                .collect();
            crate::state::render_todos(&st.todos);
            Ok("todos updated".into())
        }
        "web_fetch" => {
            let url = args["url"].as_str().ok_or_else(|| anyhow!("missing url"))?;
            crate::webfetch::fetch(url).await
        }
        "super_inline_html" => {
            let input = args["input_path"].as_str().ok_or_else(|| anyhow!("missing input_path"))?;
            let output = args["output_path"].as_str().ok_or_else(|| anyhow!("missing output_path"))?;
            crate::inliner::inline(&resolve(input), &resolve(output))?;
            Ok(format!("bundled {} -> {}", input, output))
        }
        "screenshot" => {
            let input = args["input_path"].as_str().ok_or_else(|| anyhow!("missing input_path"))?;
            let output = args["output_path"].as_str().ok_or_else(|| anyhow!("missing output_path"))?;
            let width = args["width"].as_u64().unwrap_or(1280) as u32;
            let height = args["height"].as_u64().unwrap_or(800) as u32;
            crate::export::screenshot(&resolve(input), &resolve(output), width, height)?;
            Ok(format!("saved {}", output))
        }
        "save_pdf" => {
            let input = args["input_path"].as_str().ok_or_else(|| anyhow!("missing input_path"))?;
            let output = args["output_path"].as_str().ok_or_else(|| anyhow!("missing output_path"))?;
            crate::export::print_pdf(&resolve(input), &resolve(output))?;
            Ok(format!("saved {}", output))
        }
        "github_list_tree" => {
            let url = args["url"].as_str().ok_or_else(|| anyhow!("missing url"))?;
            let (owner, repo, reference, path) = crate::github::parse_url(url)?;
            crate::github::list_tree(&owner, &repo, reference.as_deref(), path.as_deref())
        }
        "github_read_file" => {
            let url = args["url"].as_str().ok_or_else(|| anyhow!("missing url"))?;
            let (owner, repo, reference, path) = crate::github::parse_url(url)?;
            let path = path.ok_or_else(|| anyhow!("URL must point to a file (blob)"))?;
            crate::github::read_file(&owner, &repo, reference.as_deref(), &path)
        }
        "gen_pptx" => {
            let images: Vec<std::path::PathBuf> = args["images"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(|s| resolve(s)))
                        .collect()
                })
                .unwrap_or_default();
            if images.is_empty() {
                return Err(anyhow!("no images provided"));
            }
            let output = args["output_path"].as_str().ok_or_else(|| anyhow!("missing output_path"))?;
            let w_px = args["slide_width_px"].as_u64().unwrap_or(1920) as i64;
            let h_px = args["slide_height_px"].as_u64().unwrap_or(1080) as i64;
            // 1px = 9525 EMU
            let w_emu = w_px * 9525;
            let h_emu = h_px * 9525;
            crate::pptx::build(&images, &resolve(output), w_emu, h_emu)?;
            Ok(format!("pptx saved: {} ({} slides)", output, images.len()))
        }
        "github_import_files" => {
            let owner = args["owner"].as_str().ok_or_else(|| anyhow!("missing owner"))?;
            let repo = args["repo"].as_str().ok_or_else(|| anyhow!("missing repo"))?;
            let reference = args["reference"].as_str();
            let paths: Vec<String> = args["paths"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            let dest = args["dest_dir"].as_str().ok_or_else(|| anyhow!("missing dest_dir"))?;
            let imported = crate::github::import_files(
                owner,
                repo,
                reference,
                &paths,
                &resolve(dest),
            )?;
            Ok(imported.join("\n"))
        }
        other => Err(anyhow!("unknown tool: {}", other)),
    }
}

fn list_recursive(dir: &Path, max_depth: usize, depth: usize, out: &mut String) -> Result<()> {
    if depth >= max_depth {
        return Ok(());
    }
    if !dir.is_dir() {
        return Ok(());
    }
    let mut entries: Vec<_> = std::fs::read_dir(dir)?.filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
        let indent = "  ".repeat(depth);
        out.push_str(&format!("{}{}{}\n", indent, name, if is_dir { "/" } else { "" }));
        if is_dir {
            list_recursive(&e.path(), max_depth, depth + 1, out)?;
        }
    }
    Ok(())
}

fn copy_any(src: &Path, dest: &Path) -> Result<()> {
    if let Some(p) = dest.parent() {
        std::fs::create_dir_all(p)?;
    }
    if src.is_dir() {
        copy_dir_recursive(src, dest)?;
    } else {
        std::fs::copy(src, dest)?;
    }
    Ok(())
}

fn copy_dir_recursive(src: &Path, dest: &Path) -> Result<()> {
    std::fs::create_dir_all(dest)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        let target = dest.join(&name);
        if path.is_dir() {
            copy_dir_recursive(&path, &target)?;
        } else {
            std::fs::copy(&path, &target)?;
        }
    }
    Ok(())
}

fn walk(dir: &Path, re: &regex::Regex, out: &mut String, depth: usize) -> Result<()> {
    if depth > 8 {
        return Ok(());
    }
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with('.') || name_str == "target" || name_str == "node_modules" {
            continue;
        }
        if path.is_dir() {
            walk(&path, re, out, depth + 1)?;
        } else if let Ok(content) = std::fs::read_to_string(&path) {
            for (i, line) in content.lines().enumerate() {
                if re.is_match(line) {
                    out.push_str(&format!("{}:{}:{}\n", path.display(), i + 1, line));
                    if out.len() > 20_000 {
                        out.push_str("[truncated]\n");
                        return Ok(());
                    }
                }
            }
        }
    }
    Ok(())
}

fn open_in_browser(target: &str) -> Result<()> {
    #[cfg(target_os = "macos")]
    Command::new("open").arg(target).spawn()?;
    #[cfg(target_os = "linux")]
    Command::new("xdg-open").arg(target).spawn()?;
    #[cfg(target_os = "windows")]
    Command::new("cmd").args(["/C", "start", target]).spawn()?;
    Ok(())
}
