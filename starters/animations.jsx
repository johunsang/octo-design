// animations.jsx — timeline-based motion engine.
// Provides: <Stage>, <Sprite start end>, useTime(), useSprite(), Easing, interpolate().

const { useState, useEffect, useRef, useContext, createContext } = React;

const Easing = {
  linear: (t) => t,
  easeIn: (t) => t * t,
  easeOut: (t) => 1 - (1 - t) * (1 - t),
  easeInOut: (t) => (t < 0.5 ? 2 * t * t : 1 - Math.pow(-2 * t + 2, 2) / 2),
  bounce: (t) => {
    const n = 7.5625, d = 2.75;
    if (t < 1 / d) return n * t * t;
    if (t < 2 / d) return n * (t -= 1.5 / d) * t + 0.75;
    if (t < 2.5 / d) return n * (t -= 2.25 / d) * t + 0.9375;
    return n * (t -= 2.625 / d) * t + 0.984375;
  },
};

function interpolate(t, inRange, outRange, easing = Easing.linear) {
  const [i0, i1] = inRange;
  const [o0, o1] = outRange;
  if (t <= i0) return o0;
  if (t >= i1) return o1;
  const progress = easing((t - i0) / (i1 - i0));
  return o0 + (o1 - o0) * progress;
}

const StageContext = createContext({ time: 0, duration: 0 });

function Stage({ duration = 10, width = 1920, height = 1080, background = "#000", children }) {
  const [time, setTime] = useState(0);
  const [playing, setPlaying] = useState(true);
  const raf = useRef();
  const last = useRef(performance.now());

  useEffect(() => {
    const tick = (now) => {
      const dt = (now - last.current) / 1000;
      last.current = now;
      if (playing) {
        setTime((t) => {
          const next = t + dt;
          return next >= duration ? 0 : next;
        });
      }
      raf.current = requestAnimationFrame(tick);
    };
    raf.current = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf.current);
  }, [playing, duration]);

  const stageStyles = {
    outer: { width: "100vw", height: "100vh", background, display: "grid", placeItems: "center", overflow: "hidden" },
    inner: { width, height, position: "relative", background, overflow: "hidden" },
    controls: { position: "fixed", bottom: 12, left: "50%", transform: "translateX(-50%)", display: "flex", alignItems: "center", gap: 12, background: "#0008", padding: "8px 12px", borderRadius: 999, zIndex: 100, color: "#fff" },
    scrubber: { width: 300, accentColor: "#fff" },
  };

  const scale = Math.min(window.innerWidth / width, window.innerHeight / height);

  return (
    <StageContext.Provider value={{ time, duration }}>
      <div style={stageStyles.outer}>
        <div style={{ ...stageStyles.inner, transform: `scale(${scale})` }}>{children}</div>
        <div style={stageStyles.controls}>
          <button onClick={() => setPlaying(!playing)} style={{ background: "transparent", color: "#fff", border: "1px solid #fff4", borderRadius: 6, padding: "4px 10px", cursor: "pointer" }}>
            {playing ? "‖" : "▶"}
          </button>
          <input
            type="range" min={0} max={duration} step={0.01} value={time}
            onChange={(e) => setTime(parseFloat(e.target.value))}
            style={stageStyles.scrubber}
          />
          <span style={{ fontFamily: "ui-monospace,monospace", fontSize: 12 }}>{time.toFixed(2)} / {duration}</span>
        </div>
      </div>
    </StageContext.Provider>
  );
}

function useTime() { return useContext(StageContext).time; }

function Sprite({ start = 0, end = Infinity, children }) {
  const t = useTime();
  if (t < start || t > end) return null;
  return children;
}

function useSprite(start, end) {
  const t = useTime();
  const active = t >= start && t <= end;
  const local = active ? (t - start) / Math.max(0.0001, end - start) : (t < start ? 0 : 1);
  return { time: t, active, progress: local, localTime: t - start };
}

Object.assign(window, { Stage, Sprite, useTime, useSprite, Easing, interpolate });
