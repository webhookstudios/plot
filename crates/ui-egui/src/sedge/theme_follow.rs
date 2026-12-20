//! Plot's side of the shared theme (`super::shared`): it follows `webhookstudios/theme.json` while
//! "Apply to all apps" is on, and a theme picked here becomes the shared one.
//!
//! The follower starts once there is a settings folder, so tests (which have none) never touch the
//! real config folder. Plot has no accent of its own: the shared accent is carried along unchanged.

use super::shared::{self, Follower};
use crate::SheetApp;

/// The id other apps and Grove know Plot by.
pub const SHARED_ID: &str = "io.github.webhookstudios.Plot";

/// The follower and what Plot last showed, so a pick made here can be told from one made elsewhere.
#[derive(Default)]
pub struct ThemeFollow {
    pub follower: Option<Follower>,
    accent: String,
    shown: (String, String),
}

impl SheetApp {
    /// One frame: starts the follower once there is a settings folder, takes in changes other apps
    /// made, and passes on a theme or mode picked here.
    pub(crate) fn shared_theme_step(&mut self, ctx: &egui::Context) {
        // The web build has no config folder to share, and no clock thread to watch it with.
        if cfg!(target_arch = "wasm32") {
            return;
        }
        if self.theme_follow.follower.is_none() {
            let Some(dir) = &self.settings_dir else { return };
            // ui.json is written on quit, so it is there for anyone who used Plot before: an update.
            let existing_user = dir.join("ui.json").exists();
            let (mut theme, mut scheme, mut accent) = (self.ui.palette.clone(), self.ui.theme_mode().to_string(), String::new());
            let mut f = Follower::new(SHARED_ID, "Plot", &mut theme, &mut scheme, &mut accent, existing_user);
            // Plot's own first-run window, which offers the themes, is its "Pick a look".
            if f.modal.take().is_some() {
                shared::mark_welcome(SHARED_ID);
            }
            if std::mem::take(&mut f.greet) {
                let text = self.ui.language.tr("Using your {theme} theme").replace("{theme}", shared::theme_label(&theme));
                // A toast shows 2.5 seconds from its stamp; this one stays a few seconds longer.
                self.toast = Some((text, crate::now_ms() + 3500.0));
            }
            self.theme_follow.accent = accent;
            self.theme_follow.follower = Some(f);
            self.take_shared_look(theme, scheme);
        }
        let Some(f) = self.theme_follow.follower.as_mut() else { return };
        let (mut theme, mut scheme, mut accent) = (self.ui.palette.clone(), self.ui.theme_mode().to_string(), self.theme_follow.accent.clone());
        if (theme.as_str(), scheme.as_str()) != (self.theme_follow.shown.0.as_str(), self.theme_follow.shown.1.as_str()) {
            // Picked here (menus, setup window, Options, a script).
            f.picked(&theme, &scheme, &accent);
            self.theme_follow.shown = (theme, scheme);
            return;
        }
        if f.poll(ctx, &mut theme, &mut scheme, &mut accent) {
            self.theme_follow.accent = accent;
            self.take_shared_look(theme, scheme);
        }
    }

    fn take_shared_look(&mut self, theme: String, scheme: String) {
        if crate::theme::is_palette(&theme) {
            self.ui.palette = theme;
        }
        match scheme.as_str() {
            "system" => self.ui.system_theme = true,
            "light" | "dark" => {
                self.ui.dark = scheme == "dark";
                self.ui.system_theme = false;
            }
            _ => {}
        }
        self.theme_follow.shown = (self.ui.palette.clone(), self.ui.theme_mode().to_string());
    }

    /// "Apply to all apps": on makes Plot's look the shared one; off keeps the look as Plot's own.
    pub(crate) fn set_follow_shared(&mut self, on: bool) {
        let (theme, scheme, accent) = (self.ui.palette.clone(), self.ui.theme_mode().to_string(), self.theme_follow.accent.clone());
        if let Some(f) = self.theme_follow.follower.as_mut() {
            f.set_follow(on, &theme, &scheme, &accent);
        }
    }

    /// Whether Plot follows the shared look, how many apps do, and whether Grove can be opened.
    pub(crate) fn follow_state(&self) -> Option<(bool, usize, bool)> {
        self.theme_follow.follower.as_ref().map(|f| (f.follow, f.following, f.grove))
    }
}
