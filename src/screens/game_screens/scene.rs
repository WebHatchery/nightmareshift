//! Warning pulse for urgent in-shift information.

use macroquad::prelude::*;

use crate::ui::colors;
use macroquad_toolkit::colors::with_alpha;
use macroquad_toolkit::math::pulse01;

/// Get a pulsing color for warning text (slow, gentle pulse)
pub(super) fn pulsing_warning_color() -> Color {
    // 3 second full cycle (0% -> 100% -> 0%)
    let alpha = pulse01(2.0 * std::f32::consts::PI / 3.0);
    with_alpha(colors::ACCENT_WARNING, alpha)
}
