// android_frame.jsx — Android device bezel with status bar and nav bar.

const androidFrameStyles = {
  frame: {
    width: 400, height: 880, borderRadius: 40, background: "#1a1a1a",
    padding: 10, boxShadow: "0 30px 60px -20px #0003",
    position: "relative", overflow: "hidden",
  },
  screen: {
    width: "100%", height: "100%", borderRadius: 32,
    background: "#fff", overflow: "hidden", position: "relative",
  },
  statusBar: {
    height: 28, display: "flex", alignItems: "center", justifyContent: "space-between",
    padding: "0 16px", fontSize: 12, color: "#000", background: "#fff",
  },
  navBar: {
    position: "absolute", bottom: 0, left: 0, right: 0, height: 40,
    display: "flex", alignItems: "center", justifyContent: "center", gap: 72,
    background: "#fff", borderTop: "1px solid #eee", fontSize: 14, color: "#666",
  },
};

function AndroidFrame({ children, time = "9:41" }) {
  return (
    <div style={androidFrameStyles.frame}>
      <div style={androidFrameStyles.screen}>
        <div style={androidFrameStyles.statusBar}>
          <span>{time}</span>
          <span>● ●● ●●●</span>
        </div>
        <div style={{ height: "calc(100% - 28px - 40px)", overflow: "auto" }}>{children}</div>
        <div style={androidFrameStyles.navBar}>
          <span>◁</span><span>○</span><span>▢</span>
        </div>
      </div>
    </div>
  );
}

Object.assign(window, { AndroidFrame });
