//! Passenger and road events surface as dialogue in the same moving cab.
use super::cockpit::{dashboard, latest_line, Choice};
use crate::{data::EncounterKind, state::GameState, ui::UiAction};

pub fn draw_interaction(state: &GameState) -> UiAction {
    if let (Some(encounter), Some(passenger)) = (
        state.pending_passenger_encounter(),
        &state.current_passenger,
    ) {
        if encounter.kind == EncounterKind::CabAction {
            return dashboard(
                state,
                &passenger.name,
                &encounter.cue,
                "",
                vec![
                    Choice::new(
                        encounter.action_label.clone(),
                        encounter.action_detail.clone(),
                        UiAction::PerformRuleAction(encounter.action_key.clone()),
                    ),
                    Choice::new(
                        "Keep driving",
                        "Leave the moment unanswered",
                        UiAction::Continue,
                    ),
                ],
            );
        }
    }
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
