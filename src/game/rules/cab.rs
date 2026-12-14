//! Dispatch cab controls and resolve the opening mirror encounters.
use super::*;
use crate::screens::Screen;

impl Game {
    /// Both the dashboard and the mirror resolve the same encounter once.
    pub(in crate::game) fn answer_mirror(&mut self, glance: bool) {
        let state = &self.game_state;
        if state.game_phase != GamePhase::Interaction
            || state.opening != Some(OpeningChoice::Pending)
        {
            return;
        }
        let (Some(fare), Some(data)) = (state.opening_fare(), &self.game_data) else {
            return;
        };
        let now = state.simulation_time;
        let mut result = GameEngine::check_rule_violation(
            &data.rules,
            "eye_contact",
            state.current_passenger_need_state.as_ref(),
            &state.current_guidelines,
        );
        let line = if glance { &fare.glance } else { &fare.road }.clone();
        if glance {
            self.note_cab_control("eye_contact");
            self.resolve_cab_rule_action(result, false, "eye_contact", now);
            self.game_state.opening = Some(OpeningChoice::Glance);
        } else {
            // Keeping the rule costs the lonely passenger. For the runner,
            // averting the gaze removes the pressure of the encounter.
            let pressure = result
                .rule
                .as_ref()
                .and_then(|r| r.follow_need_adjustment)
                .unwrap_or_default();
            result.need_adjustment = if result.violation {
                -pressure
            } else {
                pressure
            };
            result.violation = false;
            self.apply_rule_need_adjustment(&result, now);
            self.game_state.opening = Some(OpeningChoice::Road);
        }
        self.overlays.rules = false;
        self.game_state.consequence_notes.push(line);
        self.game_state.current_dialogue = None;
        self.continue_past_event();
    }

    pub(in crate::game) fn perform_rule_action(&mut self, action_key: String) {
        if action_key == "eye_contact" && self.game_state.opening_fare().is_some() {
            self.answer_mirror(true);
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
