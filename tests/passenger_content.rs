use nightmare_shift::data::{load_item_catalog, load_locations, load_passengers, RouteType};
use std::collections::HashSet;
use std::path::Path;

#[test]
fn expanded_roster_has_complete_authored_records_and_portraits() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let passengers = load_passengers();
    let locations = load_locations();
    let catalog = load_item_catalog();
    let passenger_ids: HashSet<u32> = passengers.iter().map(|passenger| passenger.id).collect();
    let location_names: HashSet<&str> = locations
        .iter()
        .map(|location| location.name.as_str())
        .collect();

    assert!(
        passengers.len() > 16,
        "the authored roster should extend past the original 16"
    );
    assert_eq!(
        passenger_ids.len(),
        passengers.len(),
        "passenger IDs must be unique"
    );

    for passenger in &passengers {
        assert!(passenger.id > 0);
        assert!(!passenger.name.trim().is_empty());
        assert!(!passenger.personal_rule.trim().is_empty());
        assert!(
            !passenger.dialogue.is_empty(),
            "{} has no dialogue",
            passenger.name
        );
        assert!(
            !passenger.tells.is_empty(),
            "{} has no authored tells",
            passenger.name
        );
        assert!(
            root.join(format!("assets/passengers/{}.png", passenger.id))
                .is_file(),
            "{} has no matching portrait",
            passenger.name
        );
        assert!(location_names.contains(passenger.pickup.as_str()));
        assert!(location_names.contains(passenger.destination.as_str()));

        let routes: HashSet<RouteType> = passenger
            .route_preferences
            .iter()
            .map(|preference| preference.route)
            .collect();
        assert_eq!(
            routes.len(),
            4,
            "{} must author all route preferences",
            passenger.name
        );
        assert!(routes.contains(&RouteType::Normal));
        assert!(routes.contains(&RouteType::Shortcut));
        assert!(routes.contains(&RouteType::Scenic));
        assert!(routes.contains(&RouteType::Police));

        for relationship in &passenger.relationships {
            assert!(
                passenger_ids.contains(relationship),
                "{} names unknown passenger {relationship}",
                passenger.name
            );
        }
        for item in passenger
            .drop_items
            .iter()
            .chain(passenger.wanted_items.iter())
        {
            assert!(
                catalog.contains(item),
                "{} names unknown item {item}",
                passenger.name
            );
        }
    }
}

/// The saved encounter must still refer to the same passenger, exception
/// and rule after a checkpoint, even on a gentle pickup.
#[test]
fn opening_fares_keep_their_mirror_rule_across_a_checkpoint() {
    use nightmare_shift::data::GameData;
    use nightmare_shift::engine::{GameEngine, RideService, RouteOutcome};
    use nightmare_shift::state::{GamePhase, GameState, OpeningChoice, PlayerStats};

    let data = GameData::load().unwrap();
    let mut state = GameState::new(0.0, &data.constants.game_constants);
    state.current_guidelines = data.guidelines.clone();
    state.opening = Some(OpeningChoice::Pending);
    let mut stats = PlayerStats::new();
    for (id, violation) in [(1, false), (8, true)] {
        assert!(RideService::spawn_passenger(&mut state, &data, 0.0));
        RideService::accept_ride(&mut state, &data.constants).unwrap();
        assert_eq!(
            RideService::choose_route(&mut state, &data, &mut stats, RouteType::Scenic, 1.0),
            RouteOutcome::Success
        );
        state = serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        assert_eq!(state.game_phase, GamePhase::Interaction);
        assert_eq!(state.current_passenger.as_ref().unwrap().id, id);
        assert!(state.opening_fare().is_some());
        let result = GameEngine::check_rule_violation(
            &data.rules,
            "eye_contact",
            state.current_passenger_need_state.as_ref(),
            &state.current_guidelines,
        );
        assert!(result.rule.is_some());
        assert_eq!(result.violation, violation);
        assert_eq!(result.need_adjustment > 0, violation);
        state.opening = Some(OpeningChoice::Glance);
        RideService::complete_ride(&mut state, &data, &mut stats, RouteType::Scenic, 2.0);
    }
    assert!(RideService::spawn_passenger(&mut state, &data, 3.0));
    assert!(state.opening.is_none());
}
