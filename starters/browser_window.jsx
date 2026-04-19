// browser_window.jsx — browser chrome with tab bar and URL.

const browserStyles = {
  frame: {
    borderRadius: 12, overflow: "hidden", background: "#fff",
    boxShadow: "0 20px 50px -10px #0002", border: "1px solid #e5e5e5",
  },
  tabBar: {
    height: 40, background: "#f2f2f2", borderBottom: "1px solid #e5e5e5",
    display: "flex", alignItems: "flex-end", padding: "0 8px", gap: 4,
  },
  tab: {
    padding: "8px 14px", background: "#fff", borderRadius: "8px 8px 0 0",
    fontSize: 13, color: "#222", fontFamily: "ui-sans-serif,system-ui,sans-serif",
    border: "1px solid #e5e5e5", borderBottom: "1px solid #fff",
  },
  urlBar: {
    height: 40, background: "#fff", borderBottom: "1px solid #e5e5e5",
    display: "flex", alignItems: "center", padding: "0 12px", gap: 12,
  },
  url: {
    flex: 1, height: 28, background: "#f2f2f2", borderRadius: 6,
    padding: "0 12px", display: "flex", alignItems: "center",
    fontSize: 12, color: "#555", fontFamily: "ui-monospace,monospace",
  },
};

function BrowserWindow({ title = "New Tab", url = "example.com", width = 1200, height = 760, children }) {
  return (
    <div style={{ ...browserStyles.frame, width, height }}>
      <div style={browserStyles.tabBar}>
        <div style={browserStyles.tab}>{title}</div>
      </div>
      <div style={browserStyles.urlBar}>
        <span style={{ color: "#888" }}>← → ⟳</span>
        <div style={browserStyles.url}>{url}</div>
      </div>
      <div style={{ height: `calc(100% - 80px)`, overflow: "auto" }}>{children}</div>
    </div>
  );
}

Object.assign(window, { BrowserWindow });
