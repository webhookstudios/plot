//! The Sedge shell that replaces GridCraft's ribbon: a header bar, a one-row format bar, an icon
//! rail and side panels. The panels reuse the ribbon tabs' own controls (same commands, names and
//! keytips), laid out to wrap in a column; `PLOT_CLASSIC_UI=1` brings the ribbon back.

pub mod kit;
pub mod panels;
pub mod shell;
pub mod theme_menu;

use egui::Ui;

fn bar_id() -> egui::Id {
    egui::Id::unique("plot.formatBarMode")
}

/// Whether the controls being drawn sit in the one-row format bar (icon only, columns as rows).
pub fn bar_mode(ui: &Ui) -> bool {
    ui.ctx().data(|d| d.get_temp::<bool>(bar_id())).unwrap_or(false)
}

/// Draws `add` with [`bar_mode`] on.
pub fn in_bar_mode<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.ctx().data_mut(|d| d.insert_temp(bar_id(), true));
    let r = add(ui);
    ui.ctx().data_mut(|d| d.insert_temp(bar_id(), false));
    r
}

/// Whether `PLOT_CLASSIC_UI=1` asks for GridCraft's ribbon (the default for [`crate::Chrome::ribbon`]).
pub fn classic_requested() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var("PLOT_CLASSIC_UI").is_ok_and(|v| v == "1")
    }
    #[cfg(target_arch = "wasm32")]
    false
}
