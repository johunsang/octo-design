# 옥토디자인 · Octo Design

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)
[![Platform: macOS](https://img.shields.io/badge/Platform-macOS%20(Apple%20Silicon)-black)](#)
[![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB)](https://tauri.app)
[![Rust](https://img.shields.io/badge/Rust-1.78%2B-orange)](https://www.rust-lang.org)

**AI 에이전트와 대화하며 HTML·카드뉴스·슬라이드·인포그래픽을 디자인하는 macOS 데스크탑 앱.**
공식 Kimi Code / Claude Code / Codex CLI 를 백엔드로 쓰는 로컬 퍼스트(Local-first) 디자인 도구입니다.

> Claude Design 의 워크플로우를 오픈소스로 재현한 프로젝트. API 키를 직접 보관하지 않고, 각 AI 의 공식 CLI 인증(OAuth) 을 그대로 위임합니다.

![screenshot placeholder](https://via.placeholder.com/1280x720/a855f7/ffffff?text=OctoDesign)

---

## ✨ 주요 기능

### 🤖 3종 AI 에이전트 전환
| 에이전트 | 설치 | 로그인 | 설명 |
| --- | --- | --- | --- |
| **Kimi Code** (Moonshot) | [설치 가이드](https://www.kimi.com/code) | `kimi login` | Kimi K2 기반, 한국어 강점 |
| **Claude Code** (Anthropic) | `npm i -g @anthropic-ai/claude-code` | `claude login` | Claude Opus/Sonnet |
| **Codex CLI** (OpenAI) | [공식 설치](https://github.com/openai/codex) | `codex login` | GPT 계열 |

에이전트는 UI 드롭다운에서 즉시 전환. 세션은 프로젝트별로 분리.

### 🎨 디자인 모드 프리셋
Claude Design 의 디자이너 지침(카드뉴스 vs 덱 구분, AI slop 회피, React+Babel 버전 고정, 스케일 규칙 등)을 **세션 첫 메시지에 자동 주입**. 🎨 토글로 ON/OFF.

### 📁 프로젝트 기반 워크스페이스
- 기본 위치: `~/Documents/옥토디자인/<프로젝트명>/`
- `＋ 새 세션` → 자동으로 타임스탬프 프로젝트 생성 (1 채팅 = 1 프로젝트)
- 프로젝트별 채팅 기록 자동 저장 (`.octo/chat.json`)
- 버전 스냅샷 (`.kimi-versions/`)

### 🖼️ 실시간 프리뷰
- 로컬 HTTP 서버(`127.0.0.1:4173`) + WebSocket 핫리로드
- iframe 자동 높이 조정 (긴 카드뉴스 전체 스크롤)
- `<deck-stage>` 감지 시 덱 모드 (키보드 내비)
- 디바이스 프레임: Mobile 375 / Mobile L 667 / Tablet 768 / Laptop 1280 / Fit
- **⛶ 새 창**: 별도 Tauri 웹뷰 창으로 프리뷰 확장

### 💾 내보내기
| 포맷 | 도구 |
| --- | --- |
| PNG / JPG | Chrome headless 스크린샷 |
| PDF | Chrome headless 인쇄 |
| ZIP (프로젝트 이미지 전체) | `📦` 버튼 — 하위폴더 포함 |

### 🔒 보안 원칙
- **API 키 절대 수집·저장 안 함** — 인증은 공식 CLI 의 OAuth/login 에 100% 위임
- `~/.octo-design/` 내부도 토큰 보관 없음
- Entitlements: JIT, unsigned memory (Tauri 웹뷰 요구사항), 샌드박스 미사용
- Developer ID 서명 + Hardened Runtime

---

## 📥 설치

### 바이너리 (권장)
[Releases](https://github.com/johunsang/octo-design/releases/latest) 에서 `옥토디자인_*.dmg` 다운로드 → 실행 → Applications 로 드래그.

> macOS 최초 실행 시 공증되지 않은 앱 경고가 뜰 수 있습니다. 시스템 환경설정 → 개인정보 보호 및 보안 → "확인 없이 열기" 로 해제.

### 소스 빌드

#### 사전 요구
- macOS (Apple Silicon, M1/M2/M3/M4)
- Rust 1.78+ (`rustup target add aarch64-apple-darwin`)
- Node.js 20+ & npm
- Google Chrome (PNG/PDF 내보내기 · headless 렌더용)
- 3개 AI CLI 중 **최소 1개** 로그인됨

#### 빌드
```bash
git clone https://github.com/johunsang/octo-design.git
cd octo-design
cd app && npm install && cd ..
cd app && npx tauri build --target aarch64-apple-darwin
```

결과물:
- `app/target/aarch64-apple-darwin/release/bundle/macos/옥토디자인.app`
- `app/target/aarch64-apple-darwin/release/bundle/dmg/옥토디자인_*.dmg`

#### 개발 모드
```bash
cd app && cargo run
```
프론트엔드만 수정했을 때는 `cargo clean -p kimi-app` 후 재빌드(Tauri 는 프론트 변경을 항상 감지하지 않음).

---

## 🚀 빠른 시작

1. 앱 실행 → **상단 드롭다운에서 AI 에이전트 선택**
2. 🔑 **로그인** — 선택한 에이전트의 OAuth 플로우가 앱 내 모달에서 시작. 브라우저에서 인증 완료
3. **＋ 새 세션** — 이름을 자동 생성한 프로젝트 생성
4. 채팅창에 요청: `"인계동 맛집 카드뉴스 10장 만들어줘"`
5. 에이전트가 HTML 작성 → 파일트리에 등장 → 클릭하면 우측 프리뷰
6. 파일을 클릭하고 **PNG / JPG / PDF** 로 저장 또는 **📦** 으로 전체 이미지 ZIP

### 자주 쓰는 명령

| 버튼 | 동작 |
| --- | --- |
| `📦` | 프로젝트 내 모든 이미지 ZIP 다운로드 |
| `↻` | 파일트리/프로젝트/상태 새로고침 |
| `＋ 새 세션` | 새 프로젝트(=새 대화) |
| `🔑` | 현재 에이전트 로그인 |
| `⛶` | 현재 파일을 새 Tauri 창에서 열기 |
| `버전` | 현재 파일을 스냅샷으로 보존 |

### 채팅 단축키
- `Enter` — 전송
- `Shift+Enter` — 줄바꿈
- 이미지 파일을 채팅창에 **드래그&드롭** — 프로젝트 `assets/` 에 저장되고 경로가 입력창에 삽입됨

---

## 🏗️ 아키텍처

```
옥토디자인.app (Tauri 2, Rust + HTML/CSS/JS)
 ├─ kimi-code (CLI 라이브러리)
 │   ├─ 로컬 프리뷰 서버 (axum + notify 핫리로드)
 │   ├─ HTML → PNG/PDF 변환 (headless Chrome)
 │   ├─ Starter 컴포넌트 임베드
 │   └─ 디자이너 시스템 프롬프트
 └─ 프론트엔드 (CodeMirror + iframe 프리뷰 + 커스텀 모달)

 서브프로세스 → Kimi / Claude / Codex CLI (공식)
              ↑
              세션 유지 (--continue / --resume / exec resume --last)
```

### 코어 모듈 (`src/`)
- `api.rs` — Kimi API 호환 클라이언트 (CLI 부가 기능용)
- `preview.rs` — axum 기반 로컬 서버 + 핫리로드 + HTML 스크립트 주입
- `export.rs` — Chrome headless 래핑 (스크린샷/PDF)
- `inliner.rs` — HTML + 자산을 단일 파일로 번들 (base64 인라인)
- `pptx.rs` — 이미지 기반 PPTX 생성
- `starters/` — `deck_stage.js`, `animations.jsx`, `ios_frame.jsx` 등 7개 템플릿

### 앱 백엔드 (`app/src/`)
- `main.rs` — Tauri IPC 커맨드 (send_message, list_projects, export_*)
- `agents.rs` — Kimi/Claude/Codex 3종 에이전트 추상화
- `preset.rs` — 디자인 가이드라인 프리셋 로더
- `capabilities/default.json` — 웹뷰 생성·다이얼로그 권한

---

## 🧭 워크플로우 예시

### 카드뉴스 (세로 스택)
```
"인계동 맛집 10선 카드뉴스 만들어줘. 420×600 세로형, 레트로 감성"
→ <section> 10개를 flex column 으로 쌓은 HTML 생성
→ 파일트리에서 클릭 → 우측 프리뷰 전체 스크롤
→ PNG 클릭 → 각 카드를 이미지로 저장
→ 📦 → ZIP 다운로드
```

### 슬라이드 덱
```
"제품 소개 5장짜리 발표 슬라이드 (16:9) 만들어줘"
→ deck_stage.js 스타터를 프로젝트에 복사
→ <deck-stage width="1920" height="1080"> 으로 5개 <section>
→ 프리뷰에서 → ← 방향키 탐색
→ PDF 로 저장
```

### 브랜드 에셋 활용
채팅창에 로고/레퍼런스 이미지를 드래그&드롭 → `assets/` 에 저장 + 경로 자동 삽입.
> "첨부한 로고 컬러로 랜딩페이지 만들어줘 [assets/logo.png]"

---

## 🔧 문제 해결

### 앱에 "개발자를 확인할 수 없음" 경고
공증(notarization) 미진행 상태로 배포된 DMG 입니다. `xattr -dr com.apple.quarantine ~/Applications/옥토디자인.app` 또는 설정 → 개인정보 보호 및 보안에서 허용.

### "kimi CLI 를 찾을 수 없습니다"
CLI 설치 후 `~/.local/bin/` · `/usr/local/bin/` · `/opt/homebrew/bin/` 중 하나에 있어야 합니다.

### 미리보기가 흰 화면
- 우측 상단 `↻` 로 새로고침
- 프리뷰 서버 재시작: `▶ 프리뷰` 다시 클릭
- 포트 4173 이 다른 프로세스에 잡혀있는지: `lsof -iTCP:4173`

### PNG/PDF 내보내기 실패
Google Chrome 이 설치되어 있어야 합니다 (`/Applications/Google Chrome.app`). Chromium/Edge/Arc 도 자동 탐지.

---

## 🔑 키워드 (SEO)

Tauri 로컬 AI 디자인 도구, macOS 데스크탑 AI 디자이너, Kimi Code 랩퍼, Claude Code 디자인, Codex CLI 디자인, 한국어 카드뉴스 AI, HTML 카드뉴스 자동생성, 슬라이드덱 AI, Claude Design 오픈소스, 로컬 퍼스트 AI, API 키 없이 Claude 사용, OAuth 기반 AI 앱, 옥토디자인 OctoDesign, Tauri Korean AI app, local-first AI design tool.

---

## 📜 라이선스

MIT License — [LICENSE](./LICENSE)

## 🙏 감사의 말

- [Tauri](https://tauri.app) — 크로스플랫폼 네이티브 앱 프레임워크
- [Kimi CLI](https://www.kimi.com/code), [Claude Code](https://claude.com/code), [OpenAI Codex CLI](https://github.com/openai/codex) — AI 에이전트 백엔드
- [CodeMirror 5](https://codemirror.net) — 인라인 코드 에디터
- Claude Design (Anthropic Labs) — 워크플로우 영감

## 🤝 기여

PR 환영. 이슈·피드백: [GitHub Issues](https://github.com/johunsang/octo-design/issues)
