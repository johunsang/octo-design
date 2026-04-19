// macos_window.jsx — macOS window chrome with traffic-light buttons.

const macWindowStyles = {
  frame: {
    borderRadius: 12, overflow: "hidden", background: "#fff",
    boxShadow: "0 20px 50px -10px #0002", border: "1px solid #e5e5e5",
  },
  titleBar: {
    height: 32, background: "#f6f6f6", borderBottom: "1px solid #e5e5e5",
    display: "flex", alignItems: "center", padding: "0 12px", gap: 8,
  },
  dot: { width: 12, height: 12, borderRadius: "50%" },
  title: { flex: 1, textAlign: "center", fontSize: 13, color: "#666", fontFamily: "ui-sans-serif,system-ui,sans-serif" },
};

function MacOSWindow({ title = "", width = 960, height = 600, children }) {
  return (
    <div style={{ ...macWindowStyles.frame, width, height }}>
      <div style={macWindowStyles.titleBar}>
        <div style={{ ...macWindowStyles.dot, background: "#ff5f57" }} />
        <div style={{ ...macWindowStyles.dot, background: "#febc2e" }} />
        <div style={{ ...macWindowStyles.dot, background: "#28c840" }} />
        <div style={macWindowStyles.title}>{title}</div>
      </div>
      <div style={{ height: `calc(100% - 32px)`, overflow: "auto" }}>{children}</div>
    </div>
  );
}

Object.assign(window, { MacOSWindow });
