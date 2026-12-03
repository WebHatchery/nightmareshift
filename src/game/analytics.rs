use super::{Game, Screen};

impl Game {
    pub fn analytics_run_state(&self) -> macroquad_toolkit::analytics::RunState {
        use macroquad_toolkit::analytics::RunState;
        match self.screen {
            Screen::Game if macroquad_toolkit::menu::is_open() => RunState::Paused,
            Screen::Game => RunState::Playing { mode: "shift" },
            Screen::GameOver => RunState::Finished {
                outcome: "lost",
                wave: None,
            },
            Screen::Success => RunState::Finished {
                outcome: "won",
                wave: None,
            },
            _ => RunState::Outside,
        }
    }

    pub fn analytics_allowed(&self) -> bool {
        self.playtest_bot.is_none()
            && !macroquad_toolkit::capture::headless::headless_requested("NIGHTMARE_SHIFT")
    }
}
