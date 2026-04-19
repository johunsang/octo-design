// deck_stage.js — slide-deck shell web component
// Handles scaling, keyboard/tap nav, slide counter, speaker-notes postMessage, localStorage persistence.
// Usage: put each slide as a direct child <section> of <deck-stage>.

(() => {
  const DESIGN_W = 1920;
  const DESIGN_H = 1080;
  const STORAGE_KEY = "deck_stage:slide_index";

  class DeckStage extends HTMLElement {
    constructor() {
      super();
      this.attachShadow({ mode: "open" });
      this.index = 0;
    }

    connectedCallback() {
      this.shadowRoot.innerHTML = `
        <style>
          :host { display:block; width:100vw; height:100vh; background:#000; overflow:hidden; position:relative; }
          .stage { position:absolute; top:50%; left:50%; width:${DESIGN_W}px; height:${DESIGN_H}px; transform-origin:center center; }
          .counter { position:fixed; bottom:12px; right:16px; font:500 14px/1 ui-sans-serif,system-ui,sans-serif; color:#fff8; z-index:10; }
          .nav { position:fixed; top:50%; transform:translateY(-50%); background:#0006; color:#fff; border:0; width:40px; height:60px; cursor:pointer; font-size:20px; z-index:10; }
          .nav:hover { background:#0009; }
          .prev { left:0; } .next { right:0; }
          :host([noscale]) .stage { transform:none !important; top:0 !important; left:0 !important; }
          ::slotted(section) { position:absolute; top:0; left:0; width:${DESIGN_W}px; height:${DESIGN_H}px; display:none; }
          ::slotted(section.active) { display:block; }
        </style>
        <div class="stage"><slot></slot></div>
        <button class="nav prev" aria-label="prev">‹</button>
        <button class="nav next" aria-label="next">›</button>
        <div class="counter"></div>
      `;

      this.stage = this.shadowRoot.querySelector(".stage");
      this.counter = this.shadowRoot.querySelector(".counter");
      this.shadowRoot.querySelector(".prev").onclick = () => this.go(this.index - 1);
      this.shadowRoot.querySelector(".next").onclick = () => this.go(this.index + 1);

      this._labelSlides();
      this._resize();
      window.addEventListener("resize", () => this._resize());
      window.addEventListener("keydown", (e) => {
        if (e.key === "ArrowRight" || e.key === " ") this.go(this.index + 1);
        if (e.key === "ArrowLeft") this.go(this.index - 1);
      });

      const saved = parseInt(localStorage.getItem(STORAGE_KEY) || "0", 10) || 0;
      this.go(saved);
    }

    _labelSlides() {
      const slides = Array.from(this.querySelectorAll(":scope > section"));
      slides.forEach((s, i) => {
        const idx = String(i + 1).padStart(2, "0");
        if (!s.hasAttribute("data-screen-label")) s.setAttribute("data-screen-label", `${idx} slide`);
        if (!s.hasAttribute("data-om-validate")) s.setAttribute("data-om-validate", "slide");
      });
      this.slides = slides;
    }

    _resize() {
      if (this.hasAttribute("noscale")) return;
      const sx = window.innerWidth / DESIGN_W;
      const sy = window.innerHeight / DESIGN_H;
      const s = Math.min(sx, sy);
      this.stage.style.transform = `translate(-50%,-50%) scale(${s})`;
    }

    go(i) {
      const n = this.slides.length;
      if (n === 0) return;
      const idx = Math.max(0, Math.min(n - 1, i));
      this.slides.forEach((s, j) => s.classList.toggle("active", j === idx));
      this.index = idx;
      this.counter.textContent = `${idx + 1} / ${n}`;
      try { localStorage.setItem(STORAGE_KEY, String(idx)); } catch {}
      try { window.parent.postMessage({ slideIndexChanged: idx }, "*"); } catch {}
    }
  }

  customElements.define("deck-stage", DeckStage);
})();
