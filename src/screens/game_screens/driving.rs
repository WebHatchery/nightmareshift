//! Route selection kept on the dashboard, with the engine's actual quotes.
use super::cockpit::{dashboard, latest_line, Choice};
use crate::data::{GameData, RouteType};
use crate::engine::RouteService;
use crate::state::{DrivingPhase, GameState, OpeningChoice, PlayerStats};
use crate::ui::UiAction;

pub fn draw_driving(state: &GameState, data: Option<&GameData>, stats: &PlayerStats) -> UiAction {
    let Some(data) = data else {
        return UiAction::None;
    };
    let r = &data.localization.ui.game.driving.routes;
    let options = [
        (RouteType::Normal, &r.normal, &r.normal_desc),
        (RouteType::Shortcut, &r.shortcut, &r.shortcut_desc),
        (RouteType::Scenic, &r.scenic, &r.scenic_desc),
        (RouteType::Police, &r.police, &r.police_desc),
    ];
    let passenger = state.current_passenger.as_ref();
    let knowledge = passenger.map_or(0, |p| stats.get_almanac_entry(p.id).knowledge_level);
    let mut choices = Vec::with_capacity(options.len());
    for (i, (route, name, description)) in options.into_iter().enumerate() {
        let quote = RouteService::quote_route(route, state, data, stats);
        let blocked = state
            .environmental_hazards
            .iter()
            .find(|hazard| hazard.blocks_route(route));
        let no_fuel = (state.fuel as u32) < quote.fuel;
        let no_time = state.time_remaining < quote.time;
        let warning = blocked
            .map(|_| "Road closed")
            .or_else(|| no_fuel.then_some(data.localization.ui.game.driving.no_fuel.as_str()))
            .or_else(|| no_time.then_some(data.localization.ui.game.driving.no_time.as_str()));
        let known = (knowledge >= 2)
            .then(|| passenger.and_then(|p| p.get_route_preference(route)))
            .flatten();
        let reason = (knowledge >= 3)
            .then(|| known.map(|p| p.reason.as_str()))
            .flatten();
        let detail = warning.map(str::to_owned).unwrap_or_else(|| {
            let short = reason.unwrap_or(description);
            known.map_or_else(
                || short.to_owned(),
                |pref| {
                    let reaction: String = pref
                        .preference
                        .display_text()
                        .chars()
                        .filter(char::is_ascii)
                        .collect();
                    format!("{} | {short}", reaction.trim())
                },
            )
        });
        let key_hint = format!("[{}]", i + 1);
        let title = format!(
            "{key_hint} {name}  |  {} min / {} fuel / risk {}",
            quote.time, quote.fuel, quote.risk
        );
        let mut choice = Choice::new(title, detail, UiAction::SelectRoute(i));
        choice.enabled = warning.is_none();
        choices.push(choice);
    }
    let pickup = state.driving_phase == Some(DrivingPhase::Pickup);
    let target = state.current_ride.as_ref().map(|ride| {
        if pickup {
            ride.pickup_location.as_str()
        } else {
            ride.destination_location.as_str()
        }
    });
    let phase = if pickup {
        &data.localization.ui.game.driving.pickup
    } else {
        &data.localization.ui.game.driving.destination
    };
    let title = target.map_or_else(|| phase.clone(), |target| format!("{phase}  {target}"));
    if let Some(fare) = state.opening_fare() {
        let line = match state.opening {
            Some(OpeningChoice::Glance) => &fare.glance,
            Some(OpeningChoice::Road) => &fare.road,
            _ => return dashboard(state, &title, "", "", choices),
        };
        return dashboard(state, &title, line, "", choices);
    }
    let prompt = latest_line(state).unwrap_or_default();
    let mut clue = data
        .get_location(target.unwrap_or_default())
        .map_or_else(String::new, |location| location.description.clone());
    if let Some(need) = &state.current_passenger_need_state {
        let pressure = format!("Passenger: {}", need.stage.label());
        clue = if clue.is_empty() {
            pressure
        } else {
            format!("{pressure} | {clue}")
        };
    }
    dashboard(state, &title, &prompt, &clue, choices)
}
