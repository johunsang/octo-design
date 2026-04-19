// 공용 커스텀 프롬프트 (WebView 내장 prompt 는 안 됨)
function askInput(title, label, defaultValue = "") {
  return new Promise((resolve) => {
    const dlg = document.getElementById("inputDialog");
    document.getElementById("inputDialogTitle").textContent = title;
    document.getElementById("inputDialogLabel").textContent = label;
    const field = document.getElementById("inputDialogField");
    field.value = defaultValue;
    const form = document.getElementById("inputDialogForm");
    const onClose = () => {
      form.removeEventListener("close", onClose);
      const returnValue = dlg.returnValue;
      if (returnValue === "ok") resolve(field.value.trim() || null);
      else resolve(null);
    };
    dlg.addEventListener("close", onClose, { once: true });
    dlg.showModal();
    setTimeout(() => field.focus(), 50);
  });
}

function askConfirm(title, message) {
  return new Promise((resolve) => {
    const dlg = document.getElementById("confirmDialog");
    document.getElementById("confirmDialogTitle").textContent = title;
    document.getElementById("confirmDialogMessage").textContent = message;
    const onClose = () => {
      dlg.removeEventListener("close", onClose);
      resolve(dlg.returnValue === "yes");
    };
    dlg.addEventListener("close", onClose, { once: true });
    dlg.showModal();
  });
}

const invoke = (() => {
  if (window.__TAURI__ && window.__TAURI__.core) return window.__TAURI__.core.invoke;
  if (window.__TAURI_INTERNALS__) return window.__TAURI_INTERNALS__.invoke;
  return async () => { throw new Error("Tauri API 주입 실패"); };
})();

// DOM
const chat = document.getElementById("chat");
const input = document.getElementById("input");
const btnSend = document.getElementById("btnSend");
const btnNewSession = document.getElementById("btnNewSession");
const btnLogin = document.getElementById("btnLogin");
const btnWorkDir = document.getElementById("btnWorkDir");
const btnPreview = document.getElementById("btnPreview");
const btnPreset = document.getElementById("btnPreset");
const presetLabel = document.getElementById("presetLabel");
const agentSelect = document.getElementById("agentSelect");
const btnReload = document.getElementById("btnReload");
const btnRefresh = document.getElementById("btnRefresh");
const btnNewProject = document.getElementById("btnNewProject");
const projectList = document.getElementById("projectList");
const btnSave = document.getElementById("btnSave");
const btnExportPng = document.getElementById("btnExportPng");
const btnExportJpg = document.getElementById("btnExportJpg");
const btnExportPdf = document.getElementById("btnExportPdf");
const btnExportHtml = document.getElementById("btnExportHtml");
const btnVersion = document.getElementById("btnVersion");
const btnCaptureUrl = document.getElementById("btnCaptureUrl");
const wdLabel = document.getElementById("wdLabel");
const statusLine = document.getElementById("statusLine");
const fileTree = document.getElementById("fileTree");
const tabs = document.querySelectorAll(".tab");
const panes = { editor: document.getElementById("paneEditor"), preview: document.getElementById("panePreview") };
const tabMeta = document.getElementById("tabMeta");
const previewFrame = document.getElementById("previewFrame");
const previewDevice = document.getElementById("previewDevice");
const previewMeta = document.getElementById("previewMeta");
const sizeGroup = document.getElementById("sizeGroup");
const btnFullscreen = document.getElementById("btnFullscreen");

// State
let editor = null;
let currentFile = null;
let currentDirty = false;
let previewUrl = null;
let inner = null;
let thinking = null;
let currentSize = { w: 0, h: 0, label: "Fit" };

function applyDeviceSize() {
  if (currentSize.w === 0) {
    previewDevice.classList.add("fit");
    previewDevice.style.width = "";
    previewDevice.style.height = "";
    previewMeta.textContent = "전체";
  } else {
    previewDevice.classList.remove("fit");
    previewDevice.style.width = currentSize.w + "px";
    previewDevice.style.height = currentSize.h + "px";
    previewMeta.textContent = `${currentSize.label} · ${currentSize.w} × ${currentSize.h}`;
  }
}

// Editor init
function initEditor() {
  editor = CodeMirror(document.getElementById("editor"), {
    value: "",
    mode: "htmlmixed",
    theme: "dracula",
    lineNumbers: true,
    lineWrapping: true,
    indentUnit: 2,
    tabSize: 2,
  });
  editor.on("change", () => {
    if (!currentFile) return;
    currentDirty = true;
    btnSave.disabled = false;
    tabMeta.textContent = currentFile + " •";
  });
}

function modeFor(path) {
  const ext = path.split(".").pop().toLowerCase();
  if (["html", "htm"].includes(ext)) return "htmlmixed";
  if (["jsx", "tsx"].includes(ext)) return "jsx";
  if (["js", "mjs", "cjs", "ts"].includes(ext)) return "javascript";
  if (ext === "css") return "css";
  if (ext === "md") return "markdown";
  if (["json", "toml", "yml", "yaml"].includes(ext)) return "javascript";
  return "htmlmixed";
}

function resetProjectView(welcomeTitle, welcomeSub) {
  currentFile = null;
  currentDirty = false;
  if (editor) editor.setValue("");
  tabMeta.textContent = "(파일 선택 안 됨)";
  btnSave.disabled = true;
  updateExportButtons();
  previewFrame.removeAttribute("srcdoc");
  previewFrame.src = "about:blank";
  chat.innerHTML = `<div class="empty">
    <div class="empty-icon">◇</div>
    <div class="empty-title">${welcomeTitle}</div>
    <div class="empty-sub">${welcomeSub}</div>
  </div>`;
  inner = null;
  switchTab("editor");
}

let projectSearchQuery = "";
let cachedProjects = [];

async function refreshProjects() {
  try {
    cachedProjects = await invoke("list_projects");
    renderProjects();
  } catch (e) {
    projectList.innerHTML = `<div style="padding:10px; color: var(--text-dim); font-size:11px;">${e}</div>`;
  }
}

function renderProjects() {
  const currentWd = (btnWorkDir.title || "").split("\n").pop();
  projectList.innerHTML = "";
  const q = projectSearchQuery.trim().toLowerCase();
  const list = q
    ? cachedProjects.filter((p) => p.name.toLowerCase().includes(q))
    : cachedProjects;
  if (list.length === 0) {
    projectList.innerHTML = `<div style="padding: 10px 12px; font-size:11.5px; color: var(--text-dim);">${
      q ? "검색 결과 없음" : "＋ 버튼으로 새 프로젝트를 만드세요"
    }</div>`;
    return;
  }
  for (const p of list) {
    const el = document.createElement("div");
    const isActive = currentWd === p.path;
    el.className = "proj-entry" + (isActive ? " active" : "");
    const label = document.createElement("span");
    label.textContent = p.name;
    label.style.cursor = "pointer";
    label.style.display = "inline-block";
    label.style.maxWidth = "calc(100% - 50px)";
    label.style.overflow = "hidden";
    label.style.textOverflow = "ellipsis";
    label.style.whiteSpace = "nowrap";
    label.style.verticalAlign = "middle";
    label.title = p.path;
    label.addEventListener("click", async () => {
      await invoke("set_work_dir", { path: p.path });
      resetProjectView(p.name, "이 프로젝트에서 작업합니다.");
      await refreshStatus();
      await refreshProjects();
      await refreshTree();
      await loadChatHistory();
    });
    el.appendChild(label);

    const actions = document.createElement("div");
    actions.className = "proj-actions";
    const renameBtn = document.createElement("button");
    renameBtn.className = "proj-action-btn";
    renameBtn.textContent = "✎";
    renameBtn.title = "이름 변경";
    renameBtn.addEventListener("click", async (e) => {
      e.stopPropagation();
      const newName = await askInput("프로젝트 이름 변경", "새 이름:", p.name);
      if (!newName || newName === p.name) return;
      try {
        await invoke("rename_project", { oldName: p.name, newName });
        await refreshProjects();
        await refreshStatus();
      } catch (err) {
        addMessage("error", "이름 변경 실패: " + err);
      }
    });
    const delBtn = document.createElement("button");
    delBtn.className = "proj-action-btn";
    delBtn.textContent = "🗑";
    delBtn.title = "삭제";
    delBtn.addEventListener("click", async (e) => {
      e.stopPropagation();
      if (!(await askConfirm("삭제", `"${p.name}" 프로젝트를 삭제할까요?\n(폴더 · 채팅 기록 · 스냅샷 모두 지워집니다)`))) return;
      try {
        await invoke("delete_project", { name: p.name });
        if (isActive) {
          resetProjectView("프로젝트 선택", "좌측에서 프로젝트를 선택하거나 ＋ 로 새 프로젝트를 만드세요.");
        }
        await refreshProjects();
        await refreshStatus();
        await refreshTree();
      } catch (err) {
        addMessage("error", "삭제 실패: " + err);
      }
    });
    actions.appendChild(renameBtn);
    actions.appendChild(delBtn);
    el.appendChild(actions);

    projectList.appendChild(el);
  }
}

document.getElementById("projectSearch")?.addEventListener("input", (e) => {
  projectSearchQuery = e.target.value;
  renderProjects();
});

// File tree
async function refreshTree() {
  try {
    const entries = await invoke("list_workspace");
    fileTree.innerHTML = "";
    for (const e of entries) {
      const div = document.createElement("div");
      const depth = e.path.split("/").length - 1;
      div.className = "tree-entry" + (e.is_dir ? " dir" : "") + (depth > 0 ? ` tree-indent-${Math.min(depth, 3)}` : "");
      if (currentFile === e.path) div.classList.add("active");
      div.textContent = (e.is_dir ? "▸ " : "  ") + e.name;
      div.title = e.path;
      if (!e.is_dir) {
        div.addEventListener("click", () => openFile(e.path));
      }
      fileTree.appendChild(div);
    }
  } catch (err) {
    fileTree.innerHTML = `<div style="padding:12px; color: var(--text-dim); font-size:11px;">${err}</div>`;
  }
}

const PREVIEW_PLACEHOLDER = `
<!doctype html><html lang="ko"><head><meta charset="utf-8"/>
<style>
html,body{margin:0;height:100%;background:#fafafa;color:#333;
font-family:-apple-system,ui-sans-serif,"Noto Sans KR",sans-serif;}
.wrap{height:100%;display:grid;place-items:center;text-align:center;padding:40px;}
.ico{font-size:64px;opacity:0.3;margin-bottom:16px;}
h1{margin:0 0 8px;font-size:22px;font-weight:600;letter-spacing:-0.02em;}
p{color:#888;margin:4px 0;font-size:14px;line-height:1.6;max-width:420px;}
code{background:#eee;padding:2px 8px;border-radius:5px;font-size:12.5px;}
</style></head><body><div class="wrap"><div>
<div class="ico">◇</div>
<h1>프리뷰 준비 완료</h1>
<p>좌측 파일 트리에서 <code>.html</code> 파일을 클릭하면 여기서 미리보기됩니다.</p>
<p>아직 파일이 없으면 채팅에서 디자인을 요청해보세요.</p>
</div></div></body></html>`;

async function ensurePreviewAuto() {
  if (previewUrl) return previewUrl;
  try {
    const url = await invoke("ensure_preview", { port: 4173 });
    previewUrl = url;
    await refreshStatus();
    if (previewFrame.src === "about:blank" || !previewFrame.src) {
      previewFrame.srcdoc = PREVIEW_PLACEHOLDER;
    }
    return url;
  } catch (e) {
    console.error("프리뷰 자동 시작 실패:", e);
    const msg = String(e).replace(/</g, "&lt;");
    previewFrame.srcdoc = `
      <!doctype html><html><head><meta charset="utf-8"/>
      <style>html,body{margin:0;height:100%;background:#fafafa;color:#333;
      font-family:-apple-system,ui-sans-serif,sans-serif;}
      .wrap{padding:40px;max-width:640px;}
      h1{font-size:20px;color:#c0392b;margin:0 0 12px;}
      pre{background:#fee;border:1px solid #fcc;border-radius:8px;padding:14px;
      font-size:12.5px;white-space:pre-wrap;word-break:break-all;color:#922;}
      p{color:#666;font-size:13px;line-height:1.6;}
      </style></head><body><div class="wrap">
      <h1>⚠ 프리뷰 서버 오류</h1>
      <pre>${msg}</pre>
      <p>잠시 후 우측 상단 <b>▶ 프리뷰</b> 를 다시 눌러보세요.</p>
      </div></body></html>`;
    return null;
  }
}

function updateExportButtons() {
  const htmlFile = currentFile && /\.html?$/i.test(currentFile);
  const hasFile = !!currentFile;
  const viewable = currentFile && (htmlFile || /\.(png|jpe?g|gif|webp|svg|bmp)$/i.test(currentFile));
  btnExportPng.disabled = !htmlFile;
  btnExportJpg.disabled = !htmlFile;
  btnExportPdf.disabled = !htmlFile;
  if (btnExportHtml) btnExportHtml.disabled = true;
  btnVersion.disabled = !hasFile;
  const btnOW = document.getElementById("btnOpenWindow");
  if (btnOW) btnOW.disabled = !viewable;
  const btnES = document.getElementById("btnExportSlides");
  if (btnES) btnES.disabled = !htmlFile;
  const btnEP = document.getElementById("btnExportPptx");
  if (btnEP) btnEP.disabled = !htmlFile;
}

async function chooseFolder(defaultPath, title = "폴더 선택") {
  const dialog = window.__TAURI__ && window.__TAURI__.dialog;
  if (dialog && dialog.open) {
    try {
      return await dialog.open({ directory: true, defaultPath, title });
    } catch { return null; }
  }
  return await askInput(title, "폴더 경로:", defaultPath);
}

document.getElementById("btnExportSlides")?.addEventListener("click", async () => {
  if (!currentFile || !/\.html?$/i.test(currentFile)) return;
  const baseName = currentFile.replace(/\.html?$/i, "");
  const defaultDir = (await invoke("get_workspace_root")) + "/" + baseName + "_slides";
  const dir = await chooseFolder(defaultDir, "슬라이드 저장 폴더");
  if (!dir) return;
  try {
    showThinking("슬라이드 렌더링 중…");
    const saved = await invoke("export_slides_images", {
      inputPath: currentFile,
      outputDir: dir,
      format: "png",
    });
    hideThinking();
    addMessage("assistant", `✓ ${saved.length}장 저장 (${dir})`);
  } catch (e) {
    hideThinking();
    addMessage("error", "슬라이드 저장 실패: " + e);
  }
});

document.getElementById("btnExportPptx")?.addEventListener("click", async () => {
  if (!currentFile || !/\.html?$/i.test(currentFile)) return;
  const baseName = currentFile.replace(/\.html?$/i, "") + ".pptx";
  const defaultPath = (await invoke("get_workspace_root")) + "/" + baseName;
  const out = await saveDialog(defaultPath, "PPTX", ["pptx"]);
  if (!out) return;
  try {
    showThinking("PPTX 생성 중…");
    const result = await invoke("export_html_pptx", {
      inputPath: currentFile,
      outputPath: out,
    });
    hideThinking();
    addMessage("assistant", `✓ PPTX 저장: ${result}`);
  } catch (e) {
    hideThinking();
    addMessage("error", "PPTX 실패: " + e);
  }
});

document.getElementById("btnOpenWindow")?.addEventListener("click", async () => {
  if (!currentFile) return;
  try {
    await invoke("open_preview_window", { path: currentFile });
  } catch (e) {
    addMessage("error", "새 창 열기 실패: " + e);
  }
});

function isImage(path) {
  return /\.(png|jpe?g|gif|webp|svg|bmp)$/i.test(path);
}
function isHtml(path) { return /\.html?$/i.test(path); }
function isViewable(path) { return isImage(path) || isHtml(path); }

async function openFile(path) {
  try {
    currentFile = path;
    currentDirty = false;
    btnSave.disabled = true;
    tabMeta.textContent = path;
    updateExportButtons();

    document.querySelectorAll(".tree-entry").forEach((n) => n.classList.remove("active"));
    document.querySelectorAll(".tree-entry").forEach((n) => {
      if (n.title === path) n.classList.add("active");
    });

    if (!isImage(path)) {
      const content = await invoke("read_workspace_file", { path });
      editor.setOption("mode", modeFor(path));
      editor.setValue(content);
    } else {
      editor.setValue("(이미지 파일 — 디자인 탭에서 확인)");
    }

    if (isHtml(path)) {
      const url = await ensurePreviewAuto();
      if (url) {
        previewFrame.removeAttribute("srcdoc");
        previewFrame.src = `${url}/${encodeURI(path)}?t=${Date.now()}`;
        switchTab("preview");
      } else {
        switchTab("editor");
      }
    } else if (isImage(path)) {
      const url = await ensurePreviewAuto();
      if (url) {
        const imgSrc = `${url}/${encodeURI(path)}?t=${Date.now()}`;
        previewFrame.removeAttribute("src");
        previewFrame.srcdoc = `
          <!doctype html><html><head><meta charset="utf-8"/>
          <style>html,body{margin:0;padding:0;background:#e8e8e8;}
          body{min-height:100vh;display:flex;align-items:flex-start;justify-content:center;padding:24px;box-sizing:border-box;}
          img{max-width:100%;height:auto;display:block;background:white;box-shadow:0 10px 30px -10px rgba(0,0,0,0.2);border-radius:8px;}</style>
          </head><body><img src="${imgSrc}"/></body></html>`;
        switchTab("preview");
      } else {
        switchTab("editor");
      }
    } else {
      switchTab("editor");
    }
  } catch (e) {
    addMessage("error", String(e));
  }
}

async function saveCurrent() {
  if (!currentFile) return;
  try {
    await invoke("write_workspace_file", { path: currentFile, content: editor.getValue() });
    currentDirty = false;
    btnSave.disabled = true;
    tabMeta.textContent = currentFile;
    if (currentFile.endsWith(".html") && previewUrl) {
      previewFrame.src = `${previewUrl}/${currentFile}?t=${Date.now()}`;
    }
  } catch (e) {
    addMessage("error", "저장 실패: " + e);
  }
}

function switchTab(name) {
  tabs.forEach((t) => t.classList.toggle("active", t.dataset.pane === name));
  Object.entries(panes).forEach(([k, el]) => el.classList.toggle("active", k === name));
  if (name === "editor" && editor) {
    setTimeout(() => editor.refresh(), 10);
  }
  if (name === "preview" && currentFile && currentFile.endsWith(".html")) {
    ensurePreviewAuto().then((url) => {
      if (url) previewFrame.removeAttribute("srcdoc");
        previewFrame.src = `${url}/${encodeURI(currentFile)}?t=${Date.now()}`;
    });
  }
}
tabs.forEach((t) => t.addEventListener("click", () => switchTab(t.dataset.pane)));

// Chat
function ensureInner() {
  if (!inner) {
    chat.innerHTML = "";
    inner = document.createElement("div");
    inner.className = "inner";
    chat.appendChild(inner);
  }
  return inner;
}
function scrollToBottom() { chat.scrollTop = chat.scrollHeight; }

function addMessage(role, content, persist = false) {
  const el = document.createElement("div");
  el.className = `msg ${role}`;
  el.textContent = content;
  ensureInner().appendChild(el);
  scrollToBottom();
  if (persist && (role === "user" || role === "assistant")) {
    invoke("append_chat_entry", {
      entry: { role, content, timestamp: Math.floor(Date.now() / 1000) },
    }).catch(() => {});
  }
}

async function loadChatHistory() {
  try {
    const history = await invoke("load_chat_history");
    if (history && history.length) {
      chat.innerHTML = "";
      inner = null;
      for (const m of history) addMessage(m.role, m.content, false);
    }
  } catch {}
}

function showThinking() {
  thinking = document.createElement("div");
  thinking.className = "thinking";
  thinking.innerHTML = `<span class="dot"></span><span class="dot"></span><span class="dot"></span> 생각 중…`;
  ensureInner().appendChild(thinking);
  scrollToBottom();
}
function hideThinking() { if (thinking) { thinking.remove(); thinking = null; } }

function shortPath(p) {
  if (!p) return "—";
  const home = "/Users/";
  if (p.startsWith(home)) {
    const rest = p.slice(home.length);
    const idx = rest.indexOf("/");
    if (idx >= 0) return rest.slice(idx + 1).split("/").slice(-2).join("/");
  }
  return p.split("/").slice(-2).join("/");
}

function populateAgents(agents, currentId) {
  if (agentSelect.options.length === agents.length && agentSelect.value === currentId) return;
  agentSelect.innerHTML = "";
  for (const a of agents) {
    const opt = document.createElement("option");
    opt.value = a.id;
    const installed = a.installed ? "" : " (미설치)";
    const logged = a.installed && !a.logged_in ? " 🔑" : "";
    opt.textContent = `${a.display_name}${installed}${logged}`;
    opt.disabled = !a.installed;
    if (a.id === currentId) opt.selected = true;
    agentSelect.appendChild(opt);
  }
}

async function refreshStatus() {
  try {
    const s = await invoke("get_status");
    btnWorkDir.title = `작업 디렉토리\n${s.work_dir}`;
    previewUrl = s.preview_url;
    const previewIcon = document.getElementById("previewIcon");
    if (previewIcon) previewIcon.textContent = previewUrl ? "●" : "▶";
    btnPreview.classList.toggle("on", !!previewUrl);
    btnPreview.title = previewUrl
      ? `프리뷰 서버 실행 중\n${previewUrl}\n\nHTML 파일을 클릭하면 프리뷰 탭에 실시간 표시됩니다.\n파일 저장 시 자동 새로고침.`
      : "프리뷰 서버 시작 — 로컬 HTTP 서버로 HTML 파일을 실시간 미리보기합니다.";
    btnPreset.classList.toggle("on", !!s.preset_enabled);
    btnPreset.title = `디자인 모드 ${s.preset_enabled ? "ON" : "OFF"}\n\n에이전트를 전문 디자이너로 변신시키는 프리셋.\nON: 매 새 세션 첫 메시지에 디자인 가이드라인\n(HTML 아티팩트 제작법, AI slop 회피, 스케일 규칙 등)을 자동 주입합니다.`;
    populateAgents(s.agents || [], s.current_agent);
    const cur = (s.agents || []).find((a) => a.id === s.current_agent) || {};
    let line = cur.display_name || "?";
    if (!cur.installed) line += " · ❌ 미설치";
    else if (!cur.logged_in) line += " · 🔑 로그인 필요";
    else {
      const ver = (cur.version.match(/\d[\d.]*/) || ["?"])[0];
      line += ` v${ver}`;
      const sess = s.session_id ? ` · ${s.session_id.slice(0, 8)}…` : " · 새 세션";
      line += sess;
    }
    if (previewUrl) line += ` · ${previewUrl}`;
    statusLine.textContent = line;
  } catch (e) {
    statusLine.textContent = `상태 로드 실패: ${e}`;
  }
}

agentSelect.addEventListener("change", async () => {
  try {
    await invoke("set_agent", { agent: agentSelect.value });
    await refreshStatus();
    addMessage("assistant", `에이전트 전환: ${agentSelect.options[agentSelect.selectedIndex].text}. 새 세션으로 시작합니다.`);
  } catch (e) {
    addMessage("error", String(e));
  }
});

async function send() {
  const text = input.value.trim();
  if (!text) return;
  input.value = "";
  input.style.height = "auto";

  addMessage("user", text, true);
  showThinking();
  btnSend.disabled = true;

  try {
    const answer = await invoke("send_message", { message: text });
    hideThinking();
    addMessage("assistant", (answer || "").trim() || "(빈 응답)", true);
    refreshStatus();
    refreshTree();
    if (currentFile) {
      try {
        const fresh = await invoke("read_workspace_file", { path: currentFile });
        if (fresh !== editor.getValue()) {
          editor.setValue(fresh);
          currentDirty = false;
          btnSave.disabled = true;
          tabMeta.textContent = currentFile;
          if (currentFile.endsWith(".html") && previewUrl) {
            previewFrame.src = `${previewUrl}/${currentFile}?t=${Date.now()}`;
          }
        }
      } catch {}
    }
  } catch (e) {
    hideThinking();
    addMessage("error", String(e));
  } finally {
    btnSend.disabled = false;
    input.focus();
  }
}

btnSend.addEventListener("click", send);
input.addEventListener("keydown", (e) => {
  if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); send(); }
});
input.addEventListener("input", () => {
  input.style.height = "auto";
  input.style.height = Math.min(200, input.scrollHeight) + "px";
});

btnNewSession.addEventListener("click", async () => {
  const makeNew = await askConfirm(
    "새 세션",
    "새 프로젝트를 만들어 거기서 작업을 시작합니다.\n현재 프로젝트는 그대로 보존됩니다."
  );
  if (!makeNew) return;
  const d = new Date();
  const pad = (n) => String(n).padStart(2, "0");
  const stamp = `${d.getFullYear()}${pad(d.getMonth() + 1)}${pad(d.getDate())}-${pad(d.getHours())}${pad(d.getMinutes())}`;
  const name = `세션-${stamp}`;
  try {
    const p = await invoke("create_project", { name });
    resetProjectView(p.name, "새 세션 · 이 프로젝트에서 작업합니다.");
    await refreshStatus();
    await refreshProjects();
    await refreshTree();
  } catch (e) {
    addMessage("error", "새 세션 생성 실패: " + e);
  }
});

// ---- 로그인 모달 ----
const loginDialog = document.getElementById("loginDialog");
const loginLog = document.getElementById("loginLog");
const loginInput = document.getElementById("loginInput");
const loginSendBtn = document.getElementById("loginSendBtn");
const loginCancelBtn = document.getElementById("loginCancelBtn");
const loginDialogTitle = document.getElementById("loginDialogTitle");

function appendLoginLog(s) {
  loginLog.textContent += s;
  loginLog.scrollTop = loginLog.scrollHeight;
}

async function listenOnce(eventName, cb) {
  if (window.__TAURI__ && window.__TAURI__.event) {
    return await window.__TAURI__.event.listen(eventName, cb);
  }
  return () => {};
}

let unlistenOutput = null;
let unlistenExit = null;
let loginActive = false;

async function openLoginModal(agentId) {
  loginLog.textContent = "";
  loginInput.value = "";
  loginDialogTitle.textContent = `${agentId} 로그인`;
  loginDialog.showModal();
  loginActive = true;

  unlistenOutput = await listenOnce("login-output", (e) => appendLoginLog(e.payload));
  unlistenExit = await listenOnce("login-exit", (e) => {
    appendLoginLog(`\n\n[종료 코드: ${e.payload}]\n`);
    loginActive = false;
    refreshStatus();
  });

  try {
    await invoke("start_login", { agent: agentId });
  } catch (e) {
    appendLoginLog(`\n[에러] ${e}\n`);
    loginActive = false;
  }
}

async function closeLoginModal() {
  try { await invoke("cancel_login"); } catch {}
  if (unlistenOutput) { try { unlistenOutput(); } catch {} unlistenOutput = null; }
  if (unlistenExit) { try { unlistenExit(); } catch {} unlistenExit = null; }
  loginActive = false;
  loginDialog.close();
  refreshStatus();
}

btnLogin.addEventListener("click", async () => {
  const name = agentSelect.value;
  await openLoginModal(name);
});

loginSendBtn.addEventListener("click", async () => {
  const v = loginInput.value;
  if (!v) return;
  try {
    await invoke("send_login_input", { text: v });
    appendLoginLog(`> ${v}\n`);
    loginInput.value = "";
  } catch (e) {
    appendLoginLog(`\n[전송 실패] ${e}\n`);
  }
});

loginInput.addEventListener("keydown", (e) => {
  if (e.key === "Enter") {
    e.preventDefault();
    loginSendBtn.click();
  }
});

loginCancelBtn.addEventListener("click", closeLoginModal);

// ---- 전체 새로고침 ----
const btnDownloadAll = document.getElementById("btnDownloadAll");
btnDownloadAll.addEventListener("click", async () => {
  try {
    const project = btnWorkDir.title.split("\n").pop().split("/").pop();
    const defaultName = (await invoke("get_workspace_root")) + "/" + (project || "images") + ".zip";
    const out = await saveDialog(defaultName, "ZIP", ["zip"]);
    if (!out) return;
    showThinking("이미지 압축 중…");
    const result = await invoke("export_project_images", { outputPath: out });
    hideThinking();
    addMessage("assistant", `📦 ZIP 저장: ${result}`);
  } catch (e) {
    hideThinking();
    addMessage("error", String(e));
  }
});

btnReload.addEventListener("click", async () => {
  await Promise.all([refreshStatus(), refreshProjects(), refreshTree()]);
  if (currentFile && previewUrl) {
    try {
      const fresh = await invoke("read_workspace_file", { path: currentFile });
      editor.setValue(fresh);
      currentDirty = false;
      btnSave.disabled = true;
      if (currentFile.endsWith(".html")) {
        previewFrame.removeAttribute("srcdoc");
        previewFrame.src = `${previewUrl}/${encodeURI(currentFile)}?t=${Date.now()}`;
      }
    } catch {}
  }
  addMessage("assistant", "↻ 새로고침 완료");
});

btnWorkDir.addEventListener("click", async () => {
  const current = btnWorkDir.title || "";
  const path = await askInput("작업 디렉토리", "경로:", current);
  if (!path) return;
  try {
    await invoke("set_work_dir", { path });
    currentFile = null;
    editor.setValue("");
    tabMeta.textContent = "(파일 선택 안 됨)";
    btnSave.disabled = true;
    await refreshStatus();
    await refreshTree();
  } catch (e) { addMessage("error", String(e)); }
});

btnPreview.addEventListener("click", async () => {
  try {
    const url = await ensurePreviewAuto();
    if (!url) return;
    if (currentFile && currentFile.endsWith(".html")) {
      previewFrame.removeAttribute("srcdoc");
        previewFrame.src = `${url}/${encodeURI(currentFile)}?t=${Date.now()}`;
      switchTab("preview");
    } else {
      previewFrame.src = url;
      switchTab("preview");
    }
  } catch (e) { addMessage("error", String(e)); }
});

btnPreset.addEventListener("click", async () => {
  try {
    const s = await invoke("get_status");
    await invoke("set_preset_enabled", { enabled: !s.preset_enabled });
    await refreshStatus();
    addMessage("assistant", `디자인 모드 ${!s.preset_enabled ? "활성화" : "비활성화"}. 다음 새 세션부터 적용됩니다.`);
  } catch (e) { addMessage("error", String(e)); }
});

async function saveDialog(defaultName, filterName, extensions) {
  const dialog = window.__TAURI__ && window.__TAURI__.dialog;
  if (!dialog) {
    return await askInput("저장", "저장 경로 (전체 경로):", defaultName);
  }
  try {
    return await dialog.save({
      defaultPath: defaultName,
      filters: [{ name: filterName, extensions }],
    });
  } catch (e) {
    return null;
  }
}

async function exportAs(format) {
  if (!currentFile || !currentFile.endsWith(".html")) return;
  const baseName = currentFile.replace(/\.html?$/i, "");
  const homePath = (await invoke("get_workspace_root")) + "/" + baseName + "." + format;
  const out = await saveDialog(homePath, format.toUpperCase(), [format]);
  if (!out) return;
  try {
    const cmd = format === "pdf" ? "export_pdf" : "export_screenshot";
    const args = format === "pdf"
      ? { inputPath: currentFile, outputPath: out }
      : { inputPath: currentFile, outputPath: out, width: 1920, height: 1200 };
    showThinking(`${format.toUpperCase()} 내보내는 중…`);
    const result = await invoke(cmd, args);
    hideThinking();
    addMessage("assistant", `✓ 저장됨: ${result}`);
  } catch (e) {
    hideThinking();
    addMessage("error", `${format.toUpperCase()} 내보내기 실패: ${e}`);
  }
}

btnExportPng.addEventListener("click", () => exportAs("png"));
btnExportJpg.addEventListener("click", () => exportAs("jpg"));
btnExportPdf.addEventListener("click", () => exportAs("pdf"));

btnExportHtml.addEventListener("click", async () => {
  if (!currentFile || !currentFile.endsWith(".html")) return;
  const baseName = currentFile.replace(/\.html?$/i, "") + ".standalone.html";
  const homePath = (await invoke("get_workspace_root")) + "/" + baseName;
  const out = await saveDialog(homePath, "HTML", ["html"]);
  if (!out) return;
  try {
    showThinking("단일 HTML 로 번들링 중…");
    const result = await invoke("export_standalone", { inputPath: currentFile, outputPath: out });
    hideThinking();
    addMessage("assistant", `✓ 단일 HTML: ${result}`);
  } catch (e) {
    hideThinking();
    addMessage("error", `번들 실패: ${e}`);
  }
});

btnVersion.addEventListener("click", async () => {
  if (!currentFile) return;
  try {
    const snap = await invoke("snapshot_file", { path: currentFile });
    addMessage("assistant", `📌 스냅샷: ${snap.label}`);
  } catch (e) {
    addMessage("error", `스냅샷 실패: ${e}`);
  }
});

sizeGroup.querySelectorAll(".size-btn").forEach((b) => {
  b.addEventListener("click", () => {
    sizeGroup.querySelectorAll(".size-btn").forEach((n) => n.classList.remove("active"));
    b.classList.add("active");
    currentSize = {
      w: parseInt(b.dataset.w, 10),
      h: parseInt(b.dataset.h, 10),
      label: b.dataset.label,
    };
    applyDeviceSize();
  });
});

previewDevice.addEventListener("click", (e) => {
  if (currentSize.w === 0) return;
  previewDevice.classList.toggle("expanded");
});

btnFullscreen.addEventListener("click", () => {
  previewDevice.classList.toggle("expanded");
});

btnCaptureUrl.addEventListener("click", async () => {
  const url = await askInput("URL 캡처", "URL (https://...):");
  if (!url) return;
  try {
    showThinking("URL 캡처 중…");
    const saved = await invoke("capture_url", { url, width: 1440, height: 900 });
    hideThinking();
    await refreshTree();
    addMessage("assistant", `📸 저장됨: ${saved}\n채팅에서 "이 캡처를 참고해서 디자인해줘" 처럼 활용 가능.`);
  } catch (e) {
    hideThinking();
    addMessage("error", `URL 캡처 실패: ${e}`);
  }
});

btnRefresh.addEventListener("click", () => { refreshTree(); refreshProjects(); });

const btnRefreshAll = document.getElementById("btnRefreshAll");
if (btnRefreshAll) {
  btnRefreshAll.addEventListener("click", async () => {
    await Promise.all([refreshProjects(), refreshTree(), refreshStatus()]);
  });
}

btnNewProject.addEventListener("click", async () => {
  const name = await askInput("새 프로젝트", "프로젝트 이름:");
  if (!name) return;
  try {
    const p = await invoke("create_project", { name });
    resetProjectView(p.name, "빈 프로젝트가 준비되었습니다. 메시지로 요청해보세요.");
    await refreshStatus();
    await refreshProjects();
    await refreshTree();
  } catch (e) {
    addMessage("error", "프로젝트 생성 실패: " + e);
  }
});
btnSave.addEventListener("click", saveCurrent);

// Ctrl/Cmd+S 저장
window.addEventListener("keydown", (e) => {
  if ((e.metaKey || e.ctrlKey) && e.key === "s") {
    e.preventDefault();
    if (!btnSave.disabled) saveCurrent();
  }
});

// iframe 자동 높이 (preview server 에서 postMessage 로 scrollHeight 보냄)
window.addEventListener("message", (e) => {
  const d = e.data;
  if (d && d.__octo === "height" && typeof d.h === "number") {
    const h = Math.max(100, d.h + 10);
    // Fit 모드에서만 iframe 자체 크기를 자동 조정 → stage 가 스크롤
    if (currentSize.w === 0) {
      previewFrame.style.height = h + "px";
      previewDevice.style.height = h + "px";
    } else {
      previewFrame.style.height = currentSize.h + "px";
    }
  }
});

// 이미지 드래그&드롭
const composer = document.querySelector(".composer");
["dragenter", "dragover"].forEach((evt) => {
  composer.addEventListener(evt, (e) => {
    e.preventDefault();
    composer.style.background = "oklch(0.3 0.04 260)";
  });
});
["dragleave", "drop"].forEach((evt) => {
  composer.addEventListener(evt, (e) => {
    e.preventDefault();
    composer.style.background = "";
  });
});
composer.addEventListener("drop", async (e) => {
  const files = Array.from(e.dataTransfer.files || []);
  for (const f of files) {
    if (!f.type.startsWith("image/")) continue;
    try {
      const bytes = new Uint8Array(await f.arrayBuffer());
      const saved = await invoke("save_image_bytes", {
        bytes: Array.from(bytes),
        filename: f.name,
      });
      addMessage("assistant", `📎 이미지 업로드: ${saved}`);
      await refreshTree();
      input.value = (input.value ? input.value + " " : "") + `[이미지: ${saved}]`;
      input.focus();
    } catch (err) {
      addMessage("error", `업로드 실패 (${f.name}): ${err}`);
    }
  }
});

// 부팅
initEditor();
applyDeviceSize();
refreshStatus().then(() => ensurePreviewAuto());
refreshProjects();
refreshTree();
loadChatHistory();
setInterval(refreshStatus, 15000);
setInterval(() => {
  if (!document.hidden) refreshTree();
}, 3000);
input.focus();
