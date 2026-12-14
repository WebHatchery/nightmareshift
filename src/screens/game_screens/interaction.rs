//! Passenger and road events surface as dialogue in the same moving cab.
use super::cockpit::{dashboard, latest_line, Choice};
use crate::{state::GameState, ui::UiAction};

pub fn draw_interaction(state: &GameState) -> UiAction {
    let clue = latest_line(state).unwrap_or_default();
    let Some(event) = &state.current_event else {
        return dashboard(
            state,
            "In the cab",
            &clue,
            "",
            vec![Choice::new("Continue", "", UiAction::Continue)],
        );
    };
    let choices = event
        .choices
        .iter()
        .enumerate()
        .map(|(i, option)| {
            let key_hint = format!("[{}]", i + 1);
            let detail = if option.required_trait.is_some() {
                "Passenger ability"
            } else {
                option.risk_type.name()
            };
            Choice::new(
                format!("{key_hint} {}", option.description),
                detail,
                UiAction::SelectEventChoice(i),
            )
        })
        .collect::<Vec<_>>();
    if choices.is_empty() {
        return dashboard(
            state,
            &event.title,
            &event.description,
            &clue,
            vec![Choice::new("Continue", "", UiAction::Continue)],
        );
    }
    dashboard(state, &event.title, &event.description, &clue, choices)
}
