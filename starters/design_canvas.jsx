// design_canvas.jsx — grid canvas for 2+ option variations side-by-side.
// Usage:
//   <DesignCanvas title="Hero" columns={3}>
//     <Cell label="Option A">...</Cell>
//     <Cell label="Option B">...</Cell>
//   </DesignCanvas>

const canvasStyles = {
  root: {
    minHeight: "100vh",
    padding: "48px 40px",
    background: "#fafafa",
    fontFamily: "ui-sans-serif,system-ui,sans-serif",
  },
  title: { fontSize: 20, fontWeight: 600, marginBottom: 24, color: "#1a1a1a" },
  grid: { display: "grid", gap: 32 },
  cell: { display: "flex", flexDirection: "column", gap: 12 },
  label: { fontSize: 13, fontWeight: 500, color: "#666", letterSpacing: "0.02em", textTransform: "uppercase" },
  frame: { background: "#fff", border: "1px solid #e5e5e5", borderRadius: 12, overflow: "hidden", minHeight: 320 },
};

function DesignCanvas({ title, columns = 2, children }) {
  return (
    <div style={canvasStyles.root}>
      {title && <div style={canvasStyles.title}>{title}</div>}
      <div style={{ ...canvasStyles.grid, gridTemplateColumns: `repeat(${columns}, minmax(0,1fr))` }}>
        {children}
      </div>
    </div>
  );
}

function Cell({ label, children }) {
  return (
    <div style={canvasStyles.cell}>
      <div style={canvasStyles.label}>{label}</div>
      <div style={canvasStyles.frame}>{children}</div>
    </div>
  );
}

Object.assign(window, { DesignCanvas, Cell });
