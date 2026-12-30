use datapulse_core::{SchemaInfo, TableKind};

/// Renders the left schema explorer sidebar. Returns a table/view name when clicked.
pub fn render(
    ui: &mut egui::Ui,
    schema: &SchemaInfo,
    selected_table: Option<&str>,
) -> Option<String> {
    let mut clicked_table = None;

    ui.heading("Schema");
    ui.separator();

    if schema.tables.is_empty() {
        ui.weak("No tables or views found.");
        return None;
    }

    egui::ScrollArea::vertical().show(ui, |ui| {
        for table in &schema.tables {
            let prefix = match table.kind {
                TableKind::Table => "[T]",
                TableKind::View => "[V]",
            };
            let is_selected = selected_table == Some(table.name.as_str());
            let header_label = format!("{prefix} {}", table.name);

            let collapsing =
                egui::CollapsingHeader::new(egui::RichText::new(header_label).strong())
                    .id_salt(("schema_table", &table.name))
                    .default_open(is_selected)
                    .show(ui, |ui| {
                        if ui.small_button("Preview first 100 rows").clicked() {
                            clicked_table = Some(table.name.clone());
                        }
                        for col in &table.columns {
                            ui.horizontal(|ui| {
                                let pk_badge = if col.is_primary_key { "PK " } else { "" };
                                ui.monospace(format!("{pk_badge}{}", col.name));
                                ui.weak(&col.data_type);
                            });
                        }
                    });

            if collapsing.header_response.double_clicked() {
                clicked_table = Some(table.name.clone());
            }
        }
    });

    clicked_table
}
