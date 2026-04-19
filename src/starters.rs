use anyhow::{anyhow, Result};

pub fn get(kind: &str) -> Result<(&'static str, &'static str)> {
    match kind {
        "deck_stage.js" => Ok(("deck_stage.js", include_str!("../starters/deck_stage.js"))),
        "design_canvas.jsx" => Ok(("design_canvas.jsx", include_str!("../starters/design_canvas.jsx"))),
        "ios_frame.jsx" => Ok(("ios_frame.jsx", include_str!("../starters/ios_frame.jsx"))),
        "android_frame.jsx" => Ok(("android_frame.jsx", include_str!("../starters/android_frame.jsx"))),
        "macos_window.jsx" => Ok(("macos_window.jsx", include_str!("../starters/macos_window.jsx"))),
        "browser_window.jsx" => Ok(("browser_window.jsx", include_str!("../starters/browser_window.jsx"))),
        "animations.jsx" => Ok(("animations.jsx", include_str!("../starters/animations.jsx"))),
        other => Err(anyhow!(
            "unknown starter kind: {}. Available: deck_stage.js, design_canvas.jsx, ios_frame.jsx, android_frame.jsx, macos_window.jsx, browser_window.jsx, animations.jsx",
            other
        )),
    }
}
