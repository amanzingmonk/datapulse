use datapulse_core::SchemaInfo;
use datapulse_sql::{CompletionKind, suggest_completions};

pub struct EditorResponse {
    pub sql_changed: bool,
    pub run_requested: bool,
}

/// Renders the SQL editor, live syntax status, and clickable schema-aware completion chips.
pub fn render(
    ui: &mut egui::Ui,
    sql_buffer: &mut String,
    schema: &SchemaInfo,
    syntax_diagnostic: &Option<String>,
) -> EditorResponse {
    let mut sql_changed = false;
    let mut run_requested = false;

    ui.horizontal(|ui| {
        ui.strong("SQL Editor");
        if ui.button("Run Query").clicked() {
            run_requested = true;
        }
        if ui.button("Clear").clicked() {
            sql_buffer.clear();
            sql_changed = true;
        }
    });

    let edit_output = egui::TextEdit::multiline(sql_buffer)
        .id_source("sql_editor_input")
        .font(egui::TextStyle::Monospace)
        .code_editor()
        .desired_rows(9)
        .desired_width(f32::INFINITY)
        .lock_focus(true)
        .show(ui);

    if edit_output.response.changed() {
        sql_changed = true;
    }

    let cursor_byte = edit_output.cursor_range.map_or(sql_buffer.len(), |range| {
        let char_idx: usize = range.primary.index.into();
        sql_buffer
            .char_indices()
            .nth(char_idx)
            .map_or(sql_buffer.len(), |(byte_idx, _)| byte_idx)
    });

    let suggestions = suggest_completions(sql_buffer, cursor_byte, schema);
    if !suggestions.is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.weak("Suggestions:");
            for item in suggestions.iter().take(8) {
                let prefix = match item.kind {
                    CompletionKind::Table => "tbl",
                    CompletionKind::Column => "col",
                    CompletionKind::Keyword => "kw",
                };
                let chip_label = format!("[{prefix}] {}", item.label);
                if ui
                    .small_button(chip_label)
                    .on_hover_text(&item.detail)
                    .clicked()
                {
                    append_completion(sql_buffer, cursor_byte, &item.label);
                    sql_changed = true;
                }
            }
        });
    }

    if let Some(diag) = syntax_diagnostic {
        ui.colored_label(
            egui::Color32::from_rgb(235, 160, 60),
            format!("Syntax warning: {diag}"),
        );
    }

    EditorResponse {
        sql_changed,
        run_requested,
    }
}

fn append_completion(sql: &mut String, cursor_byte: usize, completion: &str) {
    let clamped = cursor_byte.min(sql.len());
    let mut safe_end = clamped;
    while safe_end > 0 && !sql.is_char_boundary(safe_end) {
        safe_end -= 1;
    }

    let prefix = &sql[..safe_end];
    let replace_start = prefix
        .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .map_or(0, |idx| idx + 1);

    sql.replace_range(replace_start..safe_end, completion);
}
