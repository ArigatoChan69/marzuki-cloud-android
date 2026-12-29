//! Rendering constants stay beside the Rust view model. Paths use a 120x100 view box.
use super::*;
pub fn apply(v: &mut V) {
    let duration = n(&v["motion"]).clamp(160, 320);
    let tint = match s(&v["glass"]) {
        "Light" => 0.62,
        "Dark" => 0.86,
        _ => 0.74,
    };
    v["material"] = json!({
     "shader":include_str!("glass.agsl"),
     "folderBack":"M9 83 L9 23 Q9 12 20 12 H46 Q50 12 55 19 L60 24 H100 Q111 24 111 36 V83 Q111 92 100 92 H20 Q9 92 9 83 Z",
     "folderFront":"M11 82 L15 43 Q16 34 26 34 L105 30 Q116 30 115 41 L110 81 Q109 91 99 91 L22 93 Q10 93 11 82 Z",
     "tabs":[["house","Home","home"],["folder","Files","files"],["cloud-upload","Activity","activity"],["settings","Settings","settings"]],
     "ringMs":duration*29/10,"pressMs":(duration/2).clamp(90,150),"navMs":duration*84/100,"paneAlpha":tint,"dockAlpha":(tint+0.09_f64).min(0.92)
    });
}
