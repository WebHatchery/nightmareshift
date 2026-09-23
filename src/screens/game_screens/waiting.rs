//! Between rides: choose the next fare, refuel, or cash out the shift.

use macroquad::prelude::*;

use crate::data::GameData;
use crate::state::{GameState, PlayerStats};
use crate::ui::{
    colors, draw_cockpit_background, draw_glass_button, draw_glass_panel, draw_small_caps,
    draw_ui_text, fonts, layout, UiAction, UiRect,
};

/// Resource values belong to the HUD; this screen owns the next action.
pub fn draw_waiting(
    game_state: &GameState,
    game_data: Option<&GameData>,
    player_stats: &PlayerStats,
) -> UiAction {
    draw_cockpit_background();
    let Some(data) = game_data else {
        return UiAction::None;
    };
    let compact = screen_width() < 980.0 || screen_height() < 560.0;
    let margin = if compact { 12.0 } else { 36.0 };
    let panel = UiRect::centered_x(
        screen_width(),
        layout::STATUS_BAR_HEIGHT + margin,
        (screen_width() - margin * 2.0).min(820.0),
        284.0,
    );
    draw_glass_panel(panel, colors::BORDER);
    let inner = panel.inset(20.0);
    draw_ui_text(
        &data.localization.ui.game.waiting.looking,
        inner.x,
        inner.y + 30.0,
        if compact {
            fonts::SIZE_LG
        } else {
            fonts::SIZE_XXL
        },
        colors::TEXT_PRIMARY,
    );

    if game_state.fuel <= data.constants.fuel.low_fuel_warning as f32 {
        let warning = if game_state.fuel <= data.constants.fuel.critical_fuel as f32 {
            &data.localization.ui.game.waiting.fuel_status.critical
        } else {
            &data.localization.ui.game.waiting.fuel_status.low
        };
        draw_small_caps(
            &format!("Fuel: {warning}"),
            inner.x,
            inner.y + 72.0,
            fonts::SIZE_SM,
            colors::ACCENT_WARNING,
        );
    }

    if game_state.last_fare_night {
        draw_small_caps(
            "No station serves this fare.",
            inner.x,
            inner.y + 110.0,
            fonts::SIZE_SM,
            colors::ACCENT_DANGER,
        );
    } else if game_state.fuel < game_state.max_fuel {
        let refuel_action = draw_refuelling(
            game_state,
            data,
            player_stats,
            UiRect::new(inner.x, inner.y + 88.0, inner.w, 48.0),
        );
        if refuel_action != UiAction::None {
            return refuel_action;
        }
    }

    let action_y = inner.bottom() - 48.0;
    let can_cash_out =
        game_state.earnings >= game_state.minimum_earnings && !game_state.last_fare_night;
    let action_w = if can_cash_out {
        (inner.w - 16.0) / 2.0
    } else {
        inner.w
    };
    if can_cash_out
        && draw_glass_button(
            UiRect::new(inner.x, action_y, action_w, 48.0),
            "Cash Out Shift",
            colors::FUEL_GOOD,
            true,
        )
    {
        return UiAction::EndShift;
    }
    let find_x = if can_cash_out {
        inner.x + action_w + 16.0
    } else {
        inner.x
    };
    if draw_glass_button(
        UiRect::new(find_x, action_y, action_w, 48.0),
        &data.localization.ui.game.waiting.find_passenger,
        colors::CAB_YELLOW,
        true,
    ) {
        return UiAction::Continue;
    }
    UiAction::None
}

/// Both layouts use the same skill-adjusted quotes and affordability gates.
fn draw_refuelling(
    game_state: &GameState,
    data: &GameData,
    player_stats: &PlayerStats,
    rect: UiRect,
) -> UiAction {
    let refuel_mult =
        crate::engine::SkillModifiers::from_unlocked(&data.skills, &player_stats.unlocked_skills)
            .refuel_cost_mult;
    let fuel_needed = game_state.max_fuel - game_state.fuel;
    let full_cost = data.constants.fuel.refuel_cost(fuel_needed, refuel_mult);
    let partial_amount = data.constants.fuel.partial_refuel_amount.min(fuel_needed);
    let partial_cost = data.constants.fuel.refuel_cost(partial_amount, refuel_mult);
    let full_label = data
        .localization
        .ui
        .game
        .waiting
        .full_tank
        .replace("{}", &full_cost.to_string());
    let partial_label = data
        .localization
        .ui
        .game
        .waiting
        .partial
        .replace("{}", &partial_cost.to_string());
    let button_w = (rect.w - 16.0) / 2.0;
    if draw_glass_button(
        UiRect::new(rect.x, rect.y, button_w, rect.h),
        &full_label,
        colors::ACCENT_SKY,
        game_state.earnings >= full_cost,
    ) {
        return UiAction::RefuelFull;
    }
    if draw_glass_button(
        UiRect::new(rect.x + button_w + 16.0, rect.y, button_w, rect.h),
        &partial_label,
        colors::ACCENT_SKY,
        game_state.earnings >= partial_cost,
    ) {
        return UiAction::RefuelPartial;
    }
    if game_state.earnings < partial_cost {
        draw_small_caps(
            "Not enough earnings to refuel.",
            rect.x,
            rect.bottom() + 22.0,
            fonts::SIZE_SM,
            colors::ACCENT_WARNING,
        );
    }
    UiAction::None
}
