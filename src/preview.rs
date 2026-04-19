use anyhow::Result;
use axum::{
    body::Body,
    extract::{ws::{Message, WebSocket, WebSocketUpgrade}, State},
    http::{header, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::broadcast;

const INJECT_SCRIPT: &str = r#"<script>
(() => {
  function isDeck() {
    return !!document.querySelector("deck-stage");
  }
  // ?slide=N 쿼리로 특정 슬라이드로 이동 (export_slides_images 용)
  function applySlideParam() {
    const m = location.search.match(/[?&]slide=(\d+)/);
    if (!m) return;
    const idx = parseInt(m[1], 10);
    const deck = document.querySelector("deck-stage");
    if (deck && typeof deck.goToSlide === "function") {
      deck.goToSlide(idx);
      return;
    }
    // 일반 <section> 스택 문서: 해당 section 만 보이게
    const sections = document.querySelectorAll("body > section, deck-stage > section");
    if (sections.length > idx) {
      sections.forEach((s, i) => {
        if (i === idx) {
          s.style.display = "";
          s.scrollIntoView({ behavior: "instant", block: "start" });
        } else {
          s.style.display = "none";
        }
      });
    }
  }
  document.addEventListener("DOMContentLoaded", applySlideParam);
  window.addEventListener("load", applySlideParam);
  // Auto-height postMessage to parent (skip for full-screen deck layouts)
  function post() {
    if (isDeck()) {
      window.parent.postMessage({ __octo: "height", h: 0, deck: true }, "*");
      return;
    }
    try {
      const h = Math.max(
        document.documentElement.scrollHeight,
        document.body ? document.body.scrollHeight : 0
      );
      window.parent.postMessage({ __octo: "height", h }, "*");
    } catch {}
  }
  const obs = new ResizeObserver(post);
  if (document.body) obs.observe(document.body);
  document.addEventListener("DOMContentLoaded", () => {
    if (document.body) obs.observe(document.body);
    post();
  });
  window.addEventListener("load", post);
  setTimeout(post, 80); setTimeout(post, 300); setTimeout(post, 800);

  // Live reload
  try {
    const proto = location.protocol === "https:" ? "wss" : "ws";
    const ws = new WebSocket(`${proto}://${location.host}/__livereload`);
    ws.onmessage = (e) => { if (e.data === "reload") location.reload(); };
    ws.onclose = () => setTimeout(() => location.reload(), 1500);
  } catch {}
})();
</script>
"#;

#[derive(Clone)]
struct AppStateInner {
    tx: broadcast::Sender<()>,
    root: PathBuf,
}

pub async fn start(root: PathBuf, port: u16) -> Result<String> {
    let (tx, _) = broadcast::channel::<()>(16);
    let state = AppStateInner { tx: tx.clone(), root: root.clone() };

    let watch_root = root.clone();
    let watcher_tx = tx.clone();
    tokio::task::spawn_blocking(move || {
        let (raw_tx, raw_rx) = std::sync::mpsc::channel();
        let mut watcher: RecommendedWatcher =
            notify::recommended_watcher(raw_tx).expect("watcher");
        watcher
            .watch(&watch_root, RecursiveMode::Recursive)
            .expect("watch");
        let _keep = Arc::new(watcher);
        loop {
            match raw_rx.recv() {
                Ok(Ok(event)) => {
                    let is_interesting = matches!(
                        event.kind,
                        notify::EventKind::Create(_)
                            | notify::EventKind::Modify(_)
                            | notify::EventKind::Remove(_)
                    );
                    if is_interesting {
                        let _ = watcher_tx.send(());
                    }
                }
                Ok(Err(_)) => {}
                Err(_) => break,
            }
        }
    });

    let app = Router::new()
        .route("/__livereload", get(ws_handler))
        .fallback(serve_file)
        .with_state(state);

    let addr = format!("127.0.0.1:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    let url = format!("http://{}", addr);

    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    Ok(url)
}

async fn serve_file(
    State(state): State<AppStateInner>,
    uri: Uri,
) -> Response {
    let raw = uri.path().trim_start_matches('/');
    let decoded: String = urlencoding_decode(raw);
    let mut p = state.root.clone();
    if decoded.is_empty() {
        p = p.join("index.html");
    } else {
        p = p.join(&decoded);
    }
    if p.is_dir() {
        p = p.join("index.html");
    }
    // Prevent escape
    let canonical = p.canonicalize().unwrap_or(p.clone());
    let canonical_root = state.root.canonicalize().unwrap_or(state.root.clone());
    if !canonical.starts_with(&canonical_root) {
        return (StatusCode::FORBIDDEN, "forbidden").into_response();
    }

    let ext = canonical
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let mime = mime_for(&ext);

    let bytes = match std::fs::read(&canonical) {
        Ok(b) => b,
        Err(_) => return (StatusCode::NOT_FOUND, "not found").into_response(),
    };

    // Inject script only into HTML
    let body = if ext == "html" || ext == "htm" {
        let text = String::from_utf8_lossy(&bytes).to_string();
        let injected = inject_script(&text);
        Body::from(injected.into_bytes())
    } else {
        Body::from(bytes)
    };

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, "no-cache")
        .body(body)
        .unwrap()
}

fn inject_script(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    if let Some(idx) = lower.rfind("</body>") {
        let mut out = String::with_capacity(html.len() + INJECT_SCRIPT.len());
        out.push_str(&html[..idx]);
        out.push_str(INJECT_SCRIPT);
        out.push_str(&html[idx..]);
        out
    } else {
        format!("{}{}", html, INJECT_SCRIPT)
    }
}

fn mime_for(ext: &str) -> &'static str {
    match ext {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" | "cjs" => "application/javascript; charset=utf-8",
        "jsx" | "tsx" | "ts" => "application/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "txt" => "text/plain; charset=utf-8",
        "md" => "text/markdown; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn urlencoding_decode(s: &str) -> String {
    let mut out: Vec<u8> = Vec::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push(h * 16 + l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_default()
}
fn hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppStateInner>,
) -> impl IntoResponse {
    let rx = state.tx.subscribe();
    ws.on_upgrade(move |socket| handle_socket(socket, rx))
}

async fn handle_socket(mut socket: WebSocket, mut rx: broadcast::Receiver<()>) {
    while rx.recv().await.is_ok() {
        if socket.send(Message::Text("reload".into())).await.is_err() {
            break;
        }
    }
}
