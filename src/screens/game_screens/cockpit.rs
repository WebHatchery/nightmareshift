//! The campaign's common windscreen, mirror and low dashboard.
use macroquad::prelude::*;

use crate::{
    data::{EncounterKind, WeatherIntensity, WeatherType},
    screens::rain_ride_road,
    state::{DialogueSpeaker, DrivingPhase, GamePhase, GameState, PassengerEncounterStatus},
    ui::{
        colors, draw_glass_button, draw_passenger_reflection, draw_ui_text, draw_wrapped_text,
        measure_ui_text, reduced_motion, text_scale, wrapped_line_count, UiAction, UiRect,
    },
};

#[derive(Clone, Copy)]
pub(crate) struct CabView {
    pub(crate) wipers: bool,
    pub(crate) mirror: bool,
}

pub(crate) fn is_in_cab(phase: GamePhase) -> bool {
    matches!(
        phase,
        GamePhase::Driving | GamePhase::Interaction | GamePhase::GuidelineDecision
    )
}

pub(super) fn passenger_in_cab(state: &GameState) -> bool {
    state.current_passenger.is_some()
        && (state.game_phase != GamePhase::Driving
            || state.driving_phase != Some(DrivingPhase::Pickup))
}

pub(super) fn draw_view(state: &GameState, view: CabView) -> UiAction {
    let (w, h) = (screen_width(), screen_height());
    let precipitation = match state.current_weather.intensity {
        WeatherIntensity::Light => 0.40,
        WeatherIntensity::Moderate => 0.72,
        WeatherIntensity::Heavy => 1.0,
    };
    let rain = match state.current_weather.weather_type {
        WeatherType::Rain | WeatherType::Thunderstorm => precipitation,
        _ => 0.0,
    };
    let fog = match state.current_weather.weather_type {
        WeatherType::Fog => precipitation,
        WeatherType::Snow => precipitation * 0.35,
        _ => 0.0,
    };
    rain_ride_road::draw_weather(
        vec2(w, h),
        state.simulation_time as f32,
        view.wipers,
        reduced_motion(),
        rain,
        fog,
        state.headlights_on,
    );
    let pre_pickup_sign = state.driving_phase == Some(DrivingPhase::Pickup)
        && state
            .pending_passenger_encounter()
            .is_some_and(|encounter| encounter.kind != EncounterKind::CabAction);
    if passenger_in_cab(state) || pre_pickup_sign {
        if let Some(sign) = state
            .passenger_encounter()
            .and_then(|encounter| encounter.sign.as_deref())
        {
            draw_road_sign(sign, (rain == 0.0 || view.wipers) && state.headlights_on);
        }
    }
    let width = (w * 0.19).clamp(100.0, 260.0).min(w - 24.0);
    let height = (h * 0.073).clamp(44.0, 78.0);
    let mirror = UiRect::centered_x(w, if w < 720.0 { 78.0 } else { 61.0 }, width, height);
    let interactive = passenger_in_cab(state)
        && state
            .pending_passenger_encounter()
            .is_some_and(|encounter| {
                encounter.kind == EncounterKind::CabAction && encounter.action_key == "eye_contact"
            });
    let clicked = interactive && draw_glass_button(mirror, "", colors::BORDER, true);
    draw_rectangle(mirror.x, mirror.y, mirror.w, mirror.h, colors::INK);
    if passenger_in_cab(state) {
        if let Some(passenger) = state.current_passenger.as_ref() {
            let glass = mirror.inset(4.0);
            draw_reflection(state, view, glass, passenger.id);
        }
    } else {
        let glass = mirror.inset(4.0);
        draw_rectangle(
            glass.x,
            glass.y,
            glass.w,
            glass.h,
            Color::from_hex(0x17262d),
        );
        draw_line(
            glass.x,
            glass.y + glass.h * 0.38,
            glass.x + glass.w,
            glass.y + glass.h * 0.55,
            1.0,
            colors::BORDER_DIM,
        );
    }
    let focused = interactive && mirror.contains_mouse();
    draw_rectangle_lines(
        mirror.x,
        mirror.y,
        mirror.w,
        mirror.h,
        2.0,
        if focused || view.mirror {
            colors::CAB_YELLOW
        } else {
            colors::BORDER
        },
    );
    if passenger_in_cab(state) {
        let label = if interactive {
            "E  Eye contact"
        } else {
            state
                .current_passenger
                .as_ref()
                .map_or("", |p| p.name.as_str())
        };
        draw_ui_text(
            label,
            (w - measure_ui_text(label, None, 14, 1.0).width) / 2.0,
            mirror.bottom() + 19.0,
            14.0,
            colors::TEXT_PRIMARY,
        );
        if let Some(need) = state.current_passenger_need_state.as_ref() {
            let status = format!("Passenger: {}", need.stage.label());
            draw_ui_text(
                &status,
                (w - measure_ui_text(&status, None, 14, 1.0).width) / 2.0,
                mirror.bottom() + 19.0 + 20.0 * text_scale(),
                14.0,
                if crate::engine::PassengerStateMachine::is_critical(need) {
                    colors::FUEL_CRITICAL
                } else {
                    colors::TEXT_SECONDARY
                },
            );
        }
    }
    if clicked {
        UiAction::PerformRuleAction("eye_contact".into())
    } else {
        UiAction::None
    }
}

fn draw_reflection(state: &GameState, view: CabView, glass: UiRect, id: u32) {
    let double = state
        .passenger_encounter()
        .is_some_and(|encounter| encounter.double);
    if double && state.encounter_progress_status() != Some(PassengerEncounterStatus::DefaultTaken) {
        let half = glass.w * 0.5;
        for x in [glass.x, glass.x + half] {
            draw_passenger_reflection(UiRect::new(x, glass.y, half, glass.h), id);
        }
    } else {
        draw_passenger_reflection(glass, id);
    }
    let alpha = match state.encounter_progress_status() {
        Some(PassengerEncounterStatus::DefaultTaken) if !double => 0.88,
        Some(PassengerEncounterStatus::ActionTaken) => 0.08,
        _ if view.mirror => 0.10,
        _ if double => 0.22,
        _ if reduced_motion() => 0.53,
        _ => 0.49 + 0.12 * (state.simulation_time as f32 * 2.6).sin(),
    };
    draw_rectangle(
        glass.x,
        glass.y,
        glass.w,
        glass.h,
        Color::new(0.015, 0.035, 0.045, alpha),
    );
}

/// Rain scatters the lettering into streaks until a sweep clears the glass.
fn draw_road_sign(sign: &str, clear: bool) {
    let w = screen_width();
    let h = screen_height();
    let width = measure_ui_text(sign, None, 17, 1.0).width + 28.0;
    let x = (w * 0.71 - width / 2.0).min(w * 0.91 - width);
    let y = h * 0.34;
    draw_line(
        x + width / 2.0,
        y,
        x + width / 2.0,
        h * 0.49,
        4.0,
        colors::BORDER,
    );
    draw_rectangle(x, y, width, 38.0, Color::from_hex(0x154038));
    draw_rectangle_lines(x, y, width, 38.0, 2.0, colors::BORDER);
    if clear {
        draw_ui_text(sign, x + 14.0, y + 25.0, 17.0, colors::TEXT_PRIMARY);
    } else {
        for i in 0..17 {
            let left = x + 12.0 + (width - 24.0) * i as f32 / 17.0;
            draw_line(
                left,
                y + 12.0,
                left - 4.0,
                y + 24.0 + (i % 4) as f32,
                6.0,
                Color::new(0.75, 0.87, 0.87, 0.22),
            );
        }
    }
}

/// Dialogue from using a control is more useful than repeating the previous
/// passenger line; once the feedback passes, put the passenger back in focus.
pub(super) fn latest_line(state: &GameState) -> Option<String> {
    if let Some(line) = state.current_dialogue.as_ref().filter(|line| {
        let age = state.simulation_time - line.timestamp;
        (0.0..5.0).contains(&age)
    }) {
        let speaker = match line.speaker {
            DialogueSpeaker::Passenger => state
                .current_passenger
                .as_ref()
                .map_or("Passenger", |p| p.name.as_str()),
            DialogueSpeaker::Driver => "You",
            DialogueSpeaker::Narrator => "Dispatch",
        };
        return Some(format!("{speaker}: {}", line.text));
    }
    state.current_passenger_dialogue.as_ref().map(|line| {
        let speaker = state
            .current_passenger
            .as_ref()
            .map_or("Passenger", |p| p.name.as_str());
        format!("{speaker}: {line}")
    })
}

pub(super) struct Choice {
    pub(super) label: String,
    pub(super) detail: String,
    pub(super) action: UiAction,
    pub(super) enabled: bool,
}

impl Choice {
    pub(super) fn new(
        label: impl Into<String>,
        detail: impl Into<String>,
        action: UiAction,
    ) -> Self {
        Self {
            label: label.into(),
            detail: detail.into(),
            action,
            enabled: true,
        }
    }
}

/// Read the current prompt without taking the windscreen away. All actionable
/// choices draw, including the fourth event/route choice at compact width.
pub(super) fn dashboard(
    state: &GameState,
    title: &str,
    prompt: &str,
    clue: &str,
    choices: Vec<Choice>,
) -> UiAction {
    let (w, h) = (screen_width(), screen_height());
    let action = utilities(state, w);
    let margin = (w * 0.024).clamp(10.0, 28.0);
    let width = (w - 2.0 * margin).min(1220.0);
    let x = (w - width) * 0.5;
    let columns = if width >= 1010.0
        && choices
            .iter()
            .all(|choice| measure_ui_text(&choice.label, None, 17, 1.0).width < width / 4.0 - 23.0)
    {
        4
    } else if width >= 820.0 && choices.len() == 3 {
        // One row leaves the windscreen visible during a compact encounter.
        3
    } else {
        2
    };
    let columns = columns.min(choices.len().max(1));
    let gap = 6.0;
    let padding = 12.0;
    let inner = (width - 2.0 * padding).max(1.0);
    let button_w = (inner - gap * (columns - 1) as f32) / columns as f32;
    let option_size = if width < 680.0 { 14.0 } else { 17.0 };
    let has_details = choices.iter().any(|c| !c.detail.is_empty());
    let button_h = if has_details { 79.0 } else { 72.0 } * text_scale();
    let rows = choices.len().div_ceil(columns);
    let prompt_size = if h < 600.0 { 17.0 } else { 20.0 };
    let prompt_lines = if h < 600.0 { 2 } else { 3 };
    let clue_lines = 3;
    let height_for = |text: &str, size, limit| {
        if text.is_empty() {
            0.0
        } else {
            line_height(size) * text_scale() * wrapped_line_count(text, inner, size, limit) as f32
        }
    };
    let prompt_h = height_for(prompt, prompt_size, prompt_lines);
    let clue_h = height_for(clue, 15.0, clue_lines);
    let panel_h = 42.0 + prompt_h + clue_h + (button_h + gap) * rows as f32;
    let y = (h - panel_h - 11.0).max(0.0);
    draw_rectangle(
        x,
        y,
        width,
        (h - y - 7.0).max(0.0),
        Color::new(0.024, 0.036, 0.043, 0.96),
    );
    draw_line(x, y, x + width, y, 1.0, colors::BORDER);
    draw_ui_text(title, x + padding, y + 25.0, 19.0, colors::CAB_YELLOW);
    let mut cursor = y + 29.0;
    if !prompt.is_empty() {
        let step = line_height(prompt_size);
        draw_wrapped_text(
            prompt,
            (x + padding, cursor + step),
            inner,
            prompt_size,
            step,
            colors::TEXT_PRIMARY,
            prompt_lines,
        );
        cursor += prompt_h;
    }
    if !clue.is_empty() {
        let step = line_height(15.0);
        draw_wrapped_text(
            clue,
            (x + padding, cursor + step),
            inner,
            15.0,
            step,
            colors::ACCENT_SKY,
            clue_lines,
        );
        cursor += clue_h;
    }
    let mut selected = action;
    for (i, c) in choices.into_iter().enumerate() {
        let rect = UiRect::new(
            x + padding + (i % columns) as f32 * (button_w + gap),
            cursor + 7.0 + (i / columns) as f32 * (button_h + gap),
            button_w,
            button_h,
        );
        if draw_glass_button(rect, "", colors::BORDER, c.enabled) && selected == UiAction::None {
            selected = c.action;
        }
        let color = if c.enabled {
            colors::TEXT_PRIMARY
        } else {
            colors::TEXT_SECONDARY
        };
        let left = rect.x + 9.0;
        let available = (rect.w - 18.0).max(1.0);
        let lines = if c.detail.is_empty() { 3 } else { 2 };
        draw_wrapped_text(
            &c.label,
            (left, rect.y + 21.0),
            available,
            option_size,
            line_height(option_size),
            color,
            lines,
        );
        if !c.detail.is_empty() {
            draw_wrapped_text(
                &c.detail,
                (left, rect.y + 55.0 * text_scale()),
                available,
                13.0,
                line_height(13.0),
                colors::ACCENT_SKY,
                2,
            );
        }
    }
    selected
}

fn line_height(size: f32) -> f32 {
    size + 5.0
}

fn utilities(state: &GameState, w: f32) -> UiAction {
    let budget = format!(
        "{} fuel  |  {} min  |  ${}",
        state.fuel as u32, state.time_remaining, state.earnings
    );
    let mut actions = vec![
        ("Rules", UiAction::ToggleRules),
        ("Items", UiAction::ToggleInventory),
        ("Pause", UiAction::TogglePauseMenu),
    ];
    if state.current_passenger.is_some() {
        actions.insert(
            0,
            (
                "Wipers",
                UiAction::PerformRuleAction("use_wipers".to_string()),
            ),
        );
    }
    let narrow = w < 720.0;
    let total = if narrow { (w - 18.0).max(1.0) } else { 465.0 };
    // Leave the browser host's fullscreen exit clear of Pause.
    let right = w - if cfg!(target_arch = "wasm32") && w >= 820.0 {
        82.0
    } else {
        9.0
    };
    let y = if narrow { 28.0 } else { 8.0 };
    let width = (total - 5.0 * (actions.len() - 1) as f32) / actions.len() as f32;
    let detail = if state.wards_in_hand() > 0 && !narrow {
        format!("{budget}  |  {} wards", state.wards_in_hand())
    } else {
        budget
    };
    draw_ui_text(
        &detail,
        13.0,
        if narrow { 22.0 } else { 35.0 },
        16.0,
        colors::TEXT_PRIMARY,
    );
    let mut selected = UiAction::None;
    for (i, (label, action)) in actions.into_iter().enumerate() {
        let rect = UiRect::new(right - total + i as f32 * (width + 5.0), y, width, 44.0);
        let clicked = draw_glass_button(rect, "", colors::BORDER_DIM, true);
        let text = measure_ui_text(label, None, 14, 1.0);
        draw_ui_text(
            label,
            rect.x + (rect.w - text.width) / 2.0,
            rect.y + 27.0,
            14.0,
            colors::TEXT_PRIMARY,
        );
        if clicked && selected == UiAction::None {
            selected = action;
        }
    }
    selected
}
