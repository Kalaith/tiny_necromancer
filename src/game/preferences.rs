//! Device preferences: load at startup, apply immediately, and report save failures.

use super::Game;
use macroquad_toolkit::persistence::json_key_exists;
use macroquad_toolkit::settings::{GameSettings, SETTINGS_KEY};

impl Game {
    /// Restore saved preferences. Capture scenes skip this so verification stays
    /// independent of the local machine.
    pub fn load_preferences(&mut self) {
        let game_name = &self.data.config.game_name;
        if json_key_exists(game_name, SETTINGS_KEY) {
            match GameSettings::try_load(game_name) {
                Ok(settings) => self.settings = settings,
                Err(error) => self.notifications.warning(format!(
                    "Settings could not be read ({error}); using defaults."
                )),
            }
        }
        self.settings.apply_effects();
        // Browsers refuse fullscreen without a tap, so web play starts windowed
        // and the player re-enters it from Settings or the page's own button.
        #[cfg(not(target_arch = "wasm32"))]
        if self.settings.fullscreen {
            macroquad::window::set_fullscreen(true);
        }
    }

    pub(super) fn open_settings(&mut self) {
        self.settings_open = true;
        self.camera_drag = None;
    }

    pub(super) fn close_settings(&mut self) {
        self.settings_open = false;
    }

    pub(super) fn toggle_fullscreen(&mut self) {
        self.settings.toggle_fullscreen();
        self.save_preferences();
    }

    pub(super) fn toggle_reduced_motion(&mut self) {
        self.settings.reduced_motion = !self.settings.reduced_motion;
        self.settings.apply_effects();
        self.save_preferences();
    }

    /// The change stays applied for this session either way; a failed write is
    /// shown inside Settings with a retry, not silently dropped.
    pub(super) fn save_preferences(&mut self) {
        match self.settings.save(&self.data.config.game_name) {
            Ok(()) => {
                if self.settings_error.take().is_some() {
                    self.notifications.success("Settings saved.");
                }
            }
            Err(error) => {
                self.notifications
                    .danger(format!("Settings were not saved: {error}"));
                self.settings_error = Some(error);
            }
        }
    }
}
