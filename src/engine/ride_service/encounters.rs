//! Resolve authored passenger moments through route, need, and trade state.

use crate::data::EncounterKind;
use crate::engine::PassengerStateMachine;
use crate::state::{CurrentDialogue, DialogueSpeaker, GameState, PassengerEncounterStatus};

use super::RideService;
use crate::data::RouteType;

impl RideService {
    pub(super) fn has_pickup_cab_encounter(state: &GameState) -> bool {
        state.driving_phase == Some(crate::state::DrivingPhase::Pickup)
            && state
                .pending_passenger_encounter()
                .is_some_and(|encounter| encounter.kind == EncounterKind::CabAction)
    }

    pub(super) fn board_passenger_encounter(state: &mut GameState) {
        state.game_phase = crate::state::GamePhase::Interaction;
        state.current_event = None;
        state.current_dialogue = None;
        let raise_need = state
            .pending_passenger_encounter()
            .is_some_and(|encounter| encounter.raise_need_to_warning);
        if raise_need {
            if let Some(need) = &mut state.current_passenger_need_state {
                need.level = need.level.max(need.profile.thresholds.warning);
                need.stage = crate::state::PassengerNeedState::calculate_stage(
                    need.level,
                    &need.profile.thresholds,
                );
                need.stability = 1.0 - need.level as f32 / 100.0;
            }
        }
    }

    pub(crate) fn resolve_route_encounter(
        state: &mut GameState,
        route: RouteType,
        current_time: f64,
        rules_violated_before: u32,
    ) {
        let Some(encounter) = state
            .pending_passenger_encounter()
            .filter(|encounter| encounter.kind == EncounterKind::RouteChoice)
            .cloned()
        else {
            return;
        };
        // The passenger's reaction belongs to the route, while any rule
        // violation remains a separate consequence for the driver.
        let followed = encounter.safe_routes.contains(&route);
        state.encounter_status = Some(if followed {
            PassengerEncounterStatus::ActionTaken
        } else {
            PassengerEncounterStatus::DefaultTaken
        });
        let response = if followed {
            encounter.action_response.clone()
        } else {
            encounter.default_response.clone()
        };
        Self::apply_encounter_effects(state, &encounter, followed, current_time);
        let route_remained_safe = state.rules_violated == rules_violated_before;
        Self::record_encounter_response(state, response, current_time, route_remained_safe);
    }

    /// Record the player's answer to an authored trade at drop-off. The
    /// inventory exchange itself remains owned by `Game::complete_trade`.
    pub(crate) fn resolve_trade_encounter(state: &mut GameState, accepted: bool) {
        let Some(encounter) = state
            .pending_passenger_encounter()
            .filter(|encounter| encounter.kind == EncounterKind::TradeOffer)
            .cloned()
        else {
            return;
        };
        state.encounter_status = Some(if accepted {
            PassengerEncounterStatus::ActionTaken
        } else {
            PassengerEncounterStatus::DefaultTaken
        });
        let response = if accepted {
            encounter.action_response.clone()
        } else {
            encounter.default_response.clone()
        };
        let current_time = state.simulation_time;
        Self::apply_encounter_effects(state, &encounter, accepted, current_time);
        Self::record_encounter_response(state, response, current_time, true);
    }

    fn apply_encounter_effects(
        state: &mut GameState,
        encounter: &crate::data::PassengerEncounter,
        action_taken: bool,
        current_time: f64,
    ) {
        if let Some((mut need, passenger)) = state
            .current_passenger_need_state
            .clone()
            .zip(state.current_passenger.clone())
        {
            let delta = if action_taken {
                encounter.action_need_adjustment
            } else {
                encounter.default_need_adjustment
            };
            let triggered = PassengerStateMachine::apply_stress_delta(
                &mut need,
                &passenger,
                delta,
                current_time,
            );
            state.current_passenger_need_state = Some(need);
            PassengerStateMachine::merge_detected_tells(
                &mut state.rng,
                &mut state.detected_tells,
                triggered,
                &passenger,
                state.player_trust,
                current_time,
                &state.current_guidelines,
            );
        }
        if action_taken {
            state.supernatural_protection = state
                .supernatural_protection
                .saturating_add(encounter.action_protection);
            state.adjust_player_trust(encounter.action_trust_adjustment);
        }
    }

    fn record_encounter_response(
        state: &mut GameState,
        response: String,
        current_time: f64,
        replace_dialogue: bool,
    ) {
        if response.is_empty() {
            return;
        }
        state.consequence_notes.push(response.clone());
        if replace_dialogue || state.current_dialogue.is_none() {
            state.current_dialogue = Some(CurrentDialogue {
                text: response,
                speaker: DialogueSpeaker::Passenger,
                timestamp: current_time,
            });
        }
    }
}
