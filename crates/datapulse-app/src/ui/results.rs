use datapulse_core::{CellValue, QueryResult};
use egui_extras::{Column, TableBuilder};

/// Renders the virtualized query result grid or error/empty state.
pub fn render(ui: &mut egui::Ui, result: Option<&QueryResult>, error: Option<&str>) {
    ui.strong("Results");

    if let Some(err) = error {
        ui.add_space(6.0);
        ui.colored_label(
            egui::Color32::from_rgb(240, 100, 100),
            format!("Error: {err}"),
        );
        return;
    }

    let Some(res) = result else {
        ui.add_space(6.0);
        ui.weak("Run a SQL query to view results.");
        return;
    };

    if !res.is_query {
        ui.add_space(6.0);
        ui.label(format!(
            "Statement executed successfully. {} row(s) affected in {} ms.",
            res.affected_rows, res.elapsed_ms
        ));
        return;
    }

    if res.columns.is_empty() {
        ui.add_space(6.0);
        ui.weak("Query returned no columns.");
        return;
    }

    let col_count = res.columns.len();
    let row_height = ui.text_style_height(&egui::TextStyle::Monospace) + 8.0;

    egui::ScrollArea::horizontal()
        .id_salt("results_horizontal_scroll")
        .show(ui, |ui| {
            let mut builder = TableBuilder::new(ui)
                .striped(true)
                .resizable(true)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center));

            for idx in 0..col_count {
                let col = if idx + 1 == col_count {
                    Column::remainder().at_least(110.0)
                } else {
                    Column::initial(140.0).at_least(70.0)
                };
                builder = builder.column(col);
            }

            builder
                .header(24.0, |mut header| {
                    for col in &res.columns {
                        header.col(|ui| {
                            ui.strong(&col.name).on_hover_text(&col.type_name);
                        });
                    }
                })
                .body(|body| {
                    body.rows(row_height, res.rows.len(), |mut row| {
                        let row_data = &res.rows[row.index()];
                        for cell in row_data {
                            row.col(|ui| {
                                if matches!(cell, CellValue::Null) {
                                    ui.weak("NULL");
                                } else {
                                    ui.monospace(cell.to_string());
                                }
                            });
                        }
                    });
                });
        });
}
