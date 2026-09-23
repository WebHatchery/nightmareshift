//! Shared metric tiles and warning pulse for in-shift screens.

use macroquad::prelude::*;

use crate::ui::draw_ui_text;
use crate::ui::{colors, draw_glass_panel, draw_small_caps, fonts, UiRect};
use macroquad_toolkit::colors::with_alpha;
use macroquad_toolkit::math::pulse01;

/// Get a pulsing color for warning text (slow, gentle pulse)
pub(super) fn pulsing_warning_color() -> Color {
    // 3 second full cycle (0% -> 100% -> 0%)
    let alpha = pulse01(2.0 * std::f32::consts::PI / 3.0);
    with_alpha(colors::ACCENT_WARNING, alpha)
}

pub(super) fn draw_metric_tile(rect: UiRect, label: &str, value: &str, color: Color) {
    draw_glass_panel(rect, colors::BORDER_DIM);
    let inner = rect.inset(12.0);
    draw_small_caps(
        label,
        inner.x,
        inner.y + 12.0,
        fonts::SIZE_XS,
        colors::TEXT_MUTED,
    );
    draw_ui_text(value, inner.x, inner.y + 42.0, fonts::SIZE_LG, color);
}
