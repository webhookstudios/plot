//! The Sedge shell that replaces Plot's ribbon: a header bar, a one-row format bar, an icon
//! rail and side panels. The panels reuse the ribbon tabs' own controls (same commands, names and
//! keytips), laid out to wrap in a column; `PLOT_CLASSIC_UI=1` brings the ribbon back.

pub mod assistant;
pub mod assistant_tools;
pub mod format_bar;
pub mod header;
pub mod help;
pub mod kit;
pub mod local_models;
pub mod panels;
pub mod reports;
pub mod setup;
/// The shared theme (copied from sedge-design/rust/shared.rs).
pub(crate) mod shared;
pub mod shell;
pub mod theme_follow;
pub mod theme_menu;

/// Whether `PLOT_CLASSIC_UI=1` asks for Plot's ribbon (the default for [`crate::Chrome::ribbon`]).
pub fn classic_requested() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var("PLOT_CLASSIC_UI").is_ok_and(|v| v == "1")
    }
    #[cfg(target_arch = "wasm32")]
    false
}
