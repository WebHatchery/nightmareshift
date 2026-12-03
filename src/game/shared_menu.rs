//! Wiring for the shared toolkit menu: Escape pause menu and settings page.

use super::Game;
use crate::ui::UiAction;
use macroquad_toolkit::menu::{self, MenuEvent, PauseAction};
use macroquad_toolkit::settings::{GameSettings, SettingsFeatures};

/// Load the shared settings and register the shift's pause entries.
pub(super) fn install() -> GameSettings {
    let settings = menu::install(
        "nightmare_shift",
        SettingsFeatures {
            audio: true,
            ambience: true,
            fullscreen: true,
            ..Default::default()
        },
    );
    menu::set_pause_actions(&[
        PauseAction {
            id: "help",
            label: "Help & Options",
        },
        PauseAction {
            id: "abandon",
            label: "Abandon Night (forfeits it)",
        },
    ]);
    settings
}

impl Game {
    /// React to the shared Escape menu.
    pub fn handle_menu(&mut self, event: MenuEvent) {
        match event {
            MenuEvent::SettingsApplied(settings) => self.shared_settings = settings,
            MenuEvent::ExitToMenu => self.exit_shift_to_menu(),
            MenuEvent::Action("help") => self.handle_ui_action(UiAction::OpenHelpOptions),
            MenuEvent::Action("abandon") => self.abandon_night(),
            MenuEvent::Action(_) => {}
        }
    }
}
