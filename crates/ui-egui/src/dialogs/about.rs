use super::Dialog;

/// Help ▸ About Plot: the app, its contributors and the AI models that helped. The credits
/// are compiled in (`crate::credits`, docs/contributors.md).
pub(super) fn about(ui: &mut egui::Ui, d: &mut Dialog) {
    ui.horizontal(|ui| {
        for tab in ["About", "Contributors", "Models"] {
            if ui.selectable_label(d.tab == tab, tab).clicked() {
                d.tab = tab.to_string();
            }
        }
    });
    ui.separator();
    match d.tab.as_str() {
        "Contributors" => crate::credits::contributors_ui(ui),
        "Models" => crate::credits::models_ui(ui),
        _ => {
            ui.label(egui::RichText::new("Plot").font(crate::theme::display(30.0)));
            ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
            ui.add_space(4.0);
            ui.label("A fast, native spreadsheet in Rust, from Webhook Studios.");
            ui.label("Built on GridCraft (MIT OR Apache-2.0); see NOTICE and ATTRIBUTION.md.");
            ui.hyperlink_to("github.com/webhookstudios/plot", "https://github.com/webhookstudios/plot");
        }
    }
}
