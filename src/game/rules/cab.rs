//! Dispatch cab controls and resolve passenger-authored cab encounters.
use super::*;
use crate::data::{EncounterEffect, EncounterKind};
use crate::screens::Screen;

impl Game {
    /// Resolve a passenger's authored choice once. Cab controls keep using the
    /// normal rule engine; the encounter adds its own response and need effect.
    pub(in crate::game) fn resolve_passenger_encounter(
        &mut self,
        selected_action: Option<&str>,
    ) -> bool {
        let Some(encounter) = self
            .game_state
            .pending_passenger_encounter()
            .filter(|encounter| encounter.kind == EncounterKind::CabAction)
            .cloned()
        else {
            return false;
        };
        if selected_action.is_some_and(|action| action != encounter.action_key) {
            return false;
        }

        let action_taken = selected_action.is_some();
        self.game_state.encounter_status = Some(if action_taken {
            PassengerEncounterStatus::ActionTaken
        } else {
            PassengerEncounterStatus::DefaultTaken
        });
        let now = self.game_state.simulation_time;
        let response = if action_taken {
            encounter.action_response.clone()
        } else {
            encounter.default_response.clone()
        };
        let previous_line = self
            .game_state
            .current_dialogue
            .as_ref()
            .map(|line| line.text.clone())
            .unwrap_or_default();

        if action_taken {
            if encounter.action_effect == EncounterEffect::EndRun {
                self.game_state.consequence_notes.push(response.clone());
                self.game_state.game_over_reason = Some(response.clone());
                self.end_shift(false);
                return true;
            }
            if encounter.action_key == "eye_contact" && self.game_state.opening_sequence_active() {
                if let Some(data) = self.game_data.as_ref() {
                    let result = GameEngine::check_rule_violation(
                        &data.rules,
                        &encounter.action_key,
                        self.game_state.current_passenger_need_state.as_ref(),
                        &self.game_state.current_guidelines,
                    );
                    self.note_cab_control(&encounter.action_key);
                    self.resolve_cab_rule_action(result, false, &encounter.action_key, now);
                }
            } else {
                self.perform_rule_action(encounter.action_key.clone());
            }
            self.apply_encounter_need_adjustment(encounter.action_need_adjustment);
            self.game_state.supernatural_protection = self
                .game_state
                .supernatural_protection
                .saturating_add(encounter.action_protection);
            self.game_state
                .adjust_player_trust(encounter.action_trust_adjustment);
        } else if encounter.action_key == "eye_contact" && self.game_state.opening_sequence_active()
        {
            if let Some(data) = self.game_data.as_ref() {
                let mut result = GameEngine::check_rule_violation(
                    &data.rules,
                    &encounter.action_key,
                    self.game_state.current_passenger_need_state.as_ref(),
                    &self.game_state.current_guidelines,
                );
                let pressure = result
                    .rule
                    .as_ref()
                    .and_then(|rule| rule.follow_need_adjustment)
                    .unwrap_or_default();
                result.need_adjustment = if result.violation {
                    -pressure
                } else {
                    pressure
                };
                result.violation = false;
                self.apply_rule_need_adjustment(&result, now);
            }
        } else {
            self.apply_encounter_need_adjustment(encounter.default_need_adjustment);
        }

        if !response.is_empty() {
            self.game_state.consequence_notes.push(response.clone());
        }
        self.overlays.rules = false;
        if self.game_state.game_phase == GamePhase::Interaction {
            self.continue_past_event();
            let text = if previous_line.is_empty() {
                response
            } else if response.is_empty() {
                previous_line
            } else {
                format!("{previous_line} {response}")
            };
            self.game_state.current_dialogue = Some(CurrentDialogue {
                text,
                speaker: DialogueSpeaker::Passenger,
                timestamp: now,
            });
        }
        true
    }

    fn apply_encounter_need_adjustment(&mut self, delta: i32) {
        if delta == 0 {
            return;
        }
        let (Some(mut need), Some(passenger)) = (
            self.game_state.current_passenger_need_state.clone(),
            self.game_state.current_passenger.clone(),
        ) else {
            return;
        };
        let now = self.game_state.simulation_time;
        let triggered =
            PassengerStateMachine::apply_stress_delta(&mut need, &passenger, delta, now);
        self.game_state.current_passenger_need_state = Some(need);
        PassengerStateMachine::merge_detected_tells(
            &mut self.game_state.rng,
            &mut self.game_state.detected_tells,
            triggered,
            &passenger,
            self.game_state.player_trust,
            now,
            &self.game_state.current_guidelines,
        );
    }

    pub(in crate::game) fn perform_rule_action(&mut self, action_key: String) {
        if self.resolve_passenger_encounter(Some(&action_key)) {
            return;
        }
        if !self.can_perform_cab_action(&action_key) {
            self.game_state.current_dialogue = Some(CurrentDialogue {
                text: format!(
                    "{} is not useful right now.",
                    Self::cab_action_label(&action_key)
                ),
                speaker: DialogueSpeaker::Driver,
                timestamp: self.game_state.simulation_time,
            });
            return;
        }

        self.note_cab_control(&action_key);

        if action_key == "drive_dark" && !self.game_state.headlights_on {
            self.game_state.headlights_on = true;
            self.game_state.current_dialogue = Some(CurrentDialogue {
                text: "The headlights come back on. The road gives up its nearest shapes."
                    .to_string(),
                speaker: DialogueSpeaker::Driver,
                timestamp: self.game_state.simulation_time,
            });
            return;
        }
        if action_key == "drive_dark" {
            self.game_state.headlights_on = false;
        }

        let current_time = self.game_state.simulation_time;
        let visible = GameEngine::check_rule_violation(
            &self.game_state.current_rules,
            &action_key,
            self.game_state.current_passenger_need_state.as_ref(),
            &self.game_state.current_guidelines,
        );

        if visible.violation || visible.rule.is_some() {
            self.resolve_cab_rule_action(visible, false, &action_key, current_time);
            return;
        }

        let hidden = GameEngine::check_rule_violation(
            &self.game_state.hidden_rules,
            &action_key,
            self.game_state.current_passenger_need_state.as_ref(),
            &self.game_state.current_guidelines,
        );

        if hidden.violation || hidden.rule.is_some() {
            let lands = if let Some(data) = self.game_data.as_ref() {
                GameEngine::hidden_violation_lands(&mut self.game_state.rng, &data.constants)
            } else {
                false
            };
            if !hidden.violation || lands {
                self.resolve_cab_rule_action(hidden, true, &action_key, current_time);
                return;
            }
            // Got away with it, and learned nothing by getting away with it.
            self.game_state.current_dialogue = Some(CurrentDialogue {
                text: "Something shifts in the cab, thinks better of it, and settles.".to_string(),
                speaker: DialogueSpeaker::Narrator,
                timestamp: current_time,
            });
            return;
        }

        // No rule in force forbids the action. This used to be a dead end —
        // eight cab controls whose only unforbidden effect was +0.01 trust —
        // which left the meltdown clock with no counterplay outside the
        // exception system. A comfort-upgraded cab now soothes here: each
        // channel once per ride, so the meter still climbs over a long night.
        if self.try_comfort_soothe(&action_key, current_time) {
            return;
        }

        self.game_state.adjust_player_trust(0.01);
        self.game_state.current_dialogue = Some(CurrentDialogue {
            text: format!(
                "You {}. Nothing answers.",
                Self::cab_action_phrase(&action_key)
            ),
            speaker: DialogueSpeaker::Driver,
            timestamp: current_time,
        });
    }

    fn can_perform_cab_action(&self, action_key: &str) -> bool {
        if self.screen != Screen::Game || self.game_state.current_passenger.is_none() {
            return false;
        }

        match action_key {
            "accept_tip" => self.game_state.game_phase == GamePhase::DropOff,
            "stop_vehicle" => matches!(
                self.game_state.game_phase,
                GamePhase::Driving | GamePhase::Interaction
            ),
            _ => matches!(
                self.game_state.game_phase,
                GamePhase::RideRequest
                    | GamePhase::Driving
                    | GamePhase::Interaction
                    | GamePhase::GuidelineDecision
                    | GamePhase::DropOff
            ),
        }
    }

    pub(super) fn cab_action_label(action_key: &str) -> &'static str {
        match action_key {
            "eye_contact" => "Make Eye Contact",
            "play_music" => "Play Music",
            "accept_tip" => "Accept Tip",
            "open_window" => "Open Window",
            "use_wipers" => "Use Wipers",
            "drive_dark" => "Kill Headlights",
            "use_ac" => "Use AC",
            "stop_vehicle" => "Stop Cab",
            _ => "Cab Action",
        }
    }

    pub(super) fn cab_action_phrase(action_key: &str) -> &'static str {
        match action_key {
            "eye_contact" => "meet the passenger's eyes",
            "play_music" => "turn on the radio",
            "accept_tip" => "accept the offered tip",
            "open_window" => "crack the window",
            "use_wipers" => "switch on the wipers",
            "drive_dark" => "kill the headlights",
            "use_ac" => "turn on the AC",
            "stop_vehicle" => "pull the cab over",
            _ => "try the control",
        }
    }
}
