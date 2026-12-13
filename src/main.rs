//! Nightmare Shift - A horror-themed taxi driving survival game.
//!
//! Drive supernatural passengers through the night, follow mysterious rules,
//! and try to survive until dawn.

use macroquad::prelude::*;
use macroquad_toolkit::capture;
use nightmare_shift::Game;

const DEFAULT_WINDOW_WIDTH: i32 = 1920;
const DEFAULT_WINDOW_HEIGHT: i32 = 1080;

fn window_conf() -> Conf {
    // Hide the window for capture runs, and for bot runs launched with
    // NIGHTMARE_SHIFT_HEADLESS=1. Armed here (not in main) so the window never
    // flashes onto the desktop while the game loads.
    capture::headless::arm("NIGHTMARE_SHIFT");

    // Built by hand (not capture::capture_window_conf) to keep sample_count: 0
    // and the always-off high_dpi that this game already relied on.
    Conf {
        window_title: "Nightmare Shift".to_string(),
        window_width: capture::env_i32("NIGHTMARE_SHIFT_WINDOW_WIDTH", DEFAULT_WINDOW_WIDTH),
        window_height: capture::env_i32("NIGHTMARE_SHIFT_WINDOW_HEIGHT", DEFAULT_WINDOW_HEIGHT),
        window_resizable: true,
        sample_count: 0,
        high_dpi: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    if nightmare_shift::screens::rain_ride::run_if_requested().await {
        return;
    }

    // First thing, before any data loads: a native panic leaves
    // crash_log.txt beside the save file instead of only a vanished window.
    macroquad_toolkit::crash::install_crash_log("nightmare_shift");

    let mut game = Game::new().await;

    // Screenshot harness: when NIGHTMARE_SHIFT_CAPTURE_PATH is set, seed a
    // scene, simulate deterministic frames, write a PNG, and exit.
    if let Some(configs) = capture::CaptureConfig::all_from_env("NIGHTMARE_SHIFT") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |_dt| frame(&mut game)).await;
        }
        return;
    }

    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        game.analytics_allowed(),
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
    )
    .await;

    loop {
        frame(&mut game);
        let run = game.analytics_run_state();
        analytics.observe_run(run);
        analytics.update(matches!(
            run,
            macroquad_toolkit::analytics::RunState::Playing { .. }
        ));
        next_frame().await;
    }
}

/// One frame of the game under the shared menu.
fn frame(game: &mut Game) {
    if macroquad_toolkit::menu::begin_frame() {
        game.update();
        game.handle_input();
        let action = game.draw();
        game.handle_ui_action(action);
        game.handle_playtest_bot();
        macroquad_toolkit::menu::end_frame();
    }
    while let Some(event) = macroquad_toolkit::menu::take_event() {
        game.handle_menu(event);
    }
}
