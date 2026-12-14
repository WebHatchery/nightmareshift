//! A rule is a decision in the cab, not a new full-screen menu.
use super::cockpit::{dashboard, latest_line, Choice};
use crate::{
    data::GameData,
    engine::GuidelineEngine,
    state::{GameState, PlayerStats},
    ui::UiAction,
};

fn label_with_binding(label: &str, binding: &str) -> String {
    let base = label
        .strip_suffix(')')
        .and_then(|text| text.rsplit_once(" ("))
        .map_or(label, |(base, _)| base);
    format!("{base} ({binding})")
}

pub fn draw_guideline_decision(
    state: &GameState,
    data: Option<&GameData>,
    stats: &PlayerStats,
) -> UiAction {
    let (Some(data), Some(guideline)) = (data, state.active_guideline.as_ref()) else {
        return UiAction::None;
    };
    let title = format!(
        "{}  |  {:.0}s",
        guideline.title,
        state.guideline_time_remaining.ceil().max(0.0)
    );
    let clues = state
        .detected_tells
        .iter()
        .filter(|tell| tell.related_guideline == Some(guideline.id))
        .map(|tell| tell.tell.description.as_str())
        .take(3)
        .collect::<Vec<_>>()
        .join(" / ");
    let spoken = latest_line(state).unwrap_or_default();
    let studied = state
        .current_passenger
        .as_ref()
        .filter(|p| stats.get_almanac_entry(p.id).knowledge_level >= 2);
    let almanac = studied.map(|passenger| {
        match GuidelineEngine::find_active_exception(
            guideline,
            passenger,
            &state.current_weather,
            &state.live_exceptions,
        ) {
            Some(exception) if exception.breaking_safer => {
                format!("Almanac: {}", exception.description)
            }
            Some(exception) => format!("Almanac: {} - the rule still holds", exception.description),
            None => "Almanac: no known exception tonight".to_string(),
        }
    });
    let tell = if clues.is_empty() {
        String::new()
    } else {
        format!("Tell: {clues}")
    };
    let clue = [spoken, tell, almanac.unwrap_or_default()]
        .into_iter()
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("  |  ");
    let strings = &data.localization.ui.game.guidelines;
    let controls = &stats.accessibility.key_bindings;
    dashboard(
        state,
        &title,
        &guideline.description,
        &clue,
        vec![
            Choice::new(
                label_with_binding(&strings.follow, &controls.follow),
                "",
                UiAction::FollowGuideline,
            ),
            Choice::new(
                label_with_binding(&strings.break_guideline, &controls.break_guideline),
                "",
                UiAction::BreakGuideline,
            ),
        ],
    )
}
