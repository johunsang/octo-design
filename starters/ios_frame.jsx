// ios_frame.jsx — iPhone device bezel with notch and status bar.

const iosFrameStyles = {
  frame: {
    width: 390, height: 844, borderRadius: 54, background: "#0a0a0a",
    padding: 12, boxShadow: "0 30px 60px -20px #0003",
    position: "relative", overflow: "hidden",
  },
  screen: {
    width: "100%", height: "100%", borderRadius: 42,
    background: "#fff", overflow: "hidden", position: "relative",
  },
  notch: {
    position: "absolute", top: 12, left: "50%", transform: "translateX(-50%)",
    width: 120, height: 34, background: "#0a0a0a", borderRadius: 20, zIndex: 10,
  },
  statusBar: {
    position: "absolute", top: 0, left: 0, right: 0, height: 44,
    display: "flex", alignItems: "center", justifyContent: "space-between",
    padding: "0 28px", fontSize: 15, fontWeight: 600, color: "#000", zIndex: 5,
  },
};

function IOSFrame({ children, time = "9:41" }) {
  return (
    <div style={iosFrameStyles.frame}>
      <div style={iosFrameStyles.screen}>
        <div style={iosFrameStyles.statusBar}>
          <span>{time}</span>
          <span>●●● ●● ●</span>
        </div>
        <div style={iosFrameStyles.notch} />
        <div style={{ paddingTop: 44, height: "calc(100% - 44px)" }}>{children}</div>
      </div>
    </div>
  );
}

Object.assign(window, { IOSFrame });
