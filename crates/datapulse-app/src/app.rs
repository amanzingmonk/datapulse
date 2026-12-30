use std::path::PathBuf;

use datapulse_core::{DatabaseDriver, QueryResult, SchemaInfo, SqliteDriver};
use datapulse_sql::{SqlDialectKind, split_statements, validate_sql};

use crate::ui;

const DEFAULT_SQL: &str = "\
SELECT
    p.id,
    p.name AS project_name,
    u.username AS owner,
    p.language,
    p.stars
FROM projects p
JOIN users u ON u.id = p.owner_id
ORDER BY p.stars DESC;";

pub struct DataPulseApp {
    driver: Box<dyn DatabaseDriver>,
    schema: SchemaInfo,
    sql_buffer: String,
    last_result: Option<QueryResult>,
    last_error: Option<String>,
    syntax_diagnostic: Option<String>,
    status_message: String,
    dark_mode: bool,
    selected_table: Option<String>,
}

impl DataPulseApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());

        let driver: Box<dyn DatabaseDriver> = match SqliteDriver::open_in_memory_demo() {
            Ok(db) => Box::new(db),
            Err(err) => panic!("Failed to initialize built-in SQLite demo database: {err}"),
        };

        let mut app = Self {
            driver,
            schema: SchemaInfo::default(),
            sql_buffer: DEFAULT_SQL.to_string(),
            last_result: None,
            last_error: None,
            syntax_diagnostic: None,
            status_message: "Ready".to_string(),
            dark_mode: true,
            selected_table: None,
        };

        app.refresh_schema();
        app.recompute_syntax_diagnostic();
        app.run_current_sql();
        app
    }

    pub fn open_demo_db(&mut self) {
        match SqliteDriver::open_in_memory_demo() {
            Ok(db) => {
                self.driver = Box::new(db);
                self.sql_buffer = DEFAULT_SQL.to_string();
                self.selected_table = None;
                self.refresh_schema();
                self.recompute_syntax_diagnostic();
                self.run_current_sql();
            }
            Err(err) => {
                self.last_error = Some(err.to_string());
                self.status_message = "Failed to open demo database".to_string();
            }
        }
    }

    pub fn open_sqlite_file(&mut self, path: PathBuf) {
        match SqliteDriver::open_file(&path) {
            Ok(db) => {
                self.driver = Box::new(db);
                self.selected_table = None;
                self.last_result = None;
                self.last_error = None;
                self.refresh_schema();

                if let Some(first_table) = self.schema.tables.first() {
                    let table_name = first_table.name.clone();
                    self.selected_table = Some(table_name.clone());
                    self.sql_buffer = format!("SELECT * FROM \"{table_name}\" LIMIT 100;");
                    self.recompute_syntax_diagnostic();
                    self.run_current_sql();
                } else {
                    self.sql_buffer.clear();
                    self.recompute_syntax_diagnostic();
                    self.status_message =
                        format!("Opened {} (no tables)", self.driver.display_name());
                }
            }
            Err(err) => {
                self.last_error = Some(err.to_string());
                self.status_message = "Failed to open SQLite file".to_string();
            }
        }
    }

    pub fn refresh_schema(&mut self) {
        match self.driver.introspect_schema() {
            Ok(schema) => {
                let count = schema.tables.len();
                self.schema = schema;
                self.status_message = format!("Schema refreshed ({count} objects)");
            }
            Err(err) => {
                self.last_error = Some(err.to_string());
                self.status_message = "Schema introspection failed".to_string();
            }
        }
    }

    pub fn recompute_syntax_diagnostic(&mut self) {
        match validate_sql(&self.sql_buffer, SqlDialectKind::Sqlite) {
            Ok(_) => self.syntax_diagnostic = None,
            Err(diag) => self.syntax_diagnostic = Some(diag.message),
        }
    }

    pub fn run_current_sql(&mut self) {
        let statements = split_statements(&self.sql_buffer);
        if statements.is_empty() {
            self.last_error = Some("No SQL statement to execute.".to_string());
            self.last_result = None;
            return;
        }

        let mut last_output: Option<QueryResult> = None;
        let mut total_elapsed_ms: u128 = 0;

        for stmt in &statements {
            match self.driver.execute(stmt) {
                Ok(res) => {
                    total_elapsed_ms += res.elapsed_ms;
                    last_output = Some(res);
                }
                Err(err) => {
                    self.last_error = Some(err.to_string());
                    self.last_result = None;
                    self.status_message = "Query failed".to_string();
                    return;
                }
            }
        }

        self.last_error = None;
        if let Some(res) = last_output {
            if res.is_query {
                self.status_message = format!(
                    "{} row(s) returned in {} ms",
                    res.rows.len(),
                    total_elapsed_ms
                );
            } else {
                self.status_message = format!(
                    "{} row(s) affected in {} ms",
                    res.affected_rows, total_elapsed_ms
                );
                self.refresh_schema();
            }
            self.last_result = Some(res);
        }
    }

    fn toggle_theme(&mut self, ctx: &egui::Context) {
        self.dark_mode = !self.dark_mode;
        if self.dark_mode {
            ctx.set_visuals(egui::Visuals::dark());
        } else {
            ctx.set_visuals(egui::Visuals::light());
        }
    }
}

impl eframe::App for DataPulseApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let run_shortcut = ui.input_mut(|i| {
            i.consume_shortcut(&egui::KeyboardShortcut::new(
                egui::Modifiers::COMMAND,
                egui::Key::Enter,
            ))
        });
        if run_shortcut {
            self.run_current_sql();
        }

        egui::Panel::top("top_toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("DataPulse");
                ui.separator();

                ui.label(format!(
                    "[{}] {}",
                    self.driver.engine(),
                    self.driver.display_name()
                ));

                ui.separator();

                if ui.button("Open SQLite...").clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("SQLite database", &["db", "sqlite", "sqlite3"])
                        .pick_file()
                {
                    self.open_sqlite_file(path);
                }

                if ui.button("Demo DB").clicked() {
                    self.open_demo_db();
                }

                if ui.button("Refresh Schema").clicked() {
                    self.refresh_schema();
                }

                if ui.button("Run (Ctrl+Enter)").clicked() {
                    self.run_current_sql();
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let theme_label = if self.dark_mode {
                        "Light Theme"
                    } else {
                        "Dark Theme"
                    };
                    if ui.button(theme_label).clicked() {
                        self.toggle_theme(ui);
                    }
                });
            });
        });

        egui::Panel::bottom("status_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("Engine: {}", self.driver.engine()));
                ui.separator();
                if let Some(diag) = &self.syntax_diagnostic {
                    ui.colored_label(
                        egui::Color32::from_rgb(235, 160, 60),
                        format!("Syntax: {}", truncate_single_line(diag, 96)),
                    );
                } else {
                    ui.colored_label(egui::Color32::from_rgb(100, 200, 120), "Syntax: OK");
                }
                ui.separator();
                ui.label(&self.status_message);
            });
        });

        let mut clicked_table: Option<String> = None;
        egui::Panel::left("schema_sidebar")
            .default_size(250.0)
            .resizable(true)
            .show(ui, |ui| {
                clicked_table =
                    ui::sidebar::render(ui, &self.schema, self.selected_table.as_deref());
            });

        if let Some(table_name) = clicked_table {
            self.selected_table = Some(table_name.clone());
            let escaped = table_name.replace('"', "\"\"");
            self.sql_buffer = format!("SELECT * FROM \"{escaped}\" LIMIT 100;");
            self.recompute_syntax_diagnostic();
            self.run_current_sql();
        }

        egui::CentralPanel::default().show(ui, |ui| {
            let editor_response = ui::editor::render(
                ui,
                &mut self.sql_buffer,
                &self.schema,
                &self.syntax_diagnostic,
            );
            if editor_response.sql_changed {
                self.recompute_syntax_diagnostic();
            }
            if editor_response.run_requested {
                self.run_current_sql();
            }

            ui.separator();

            ui::results::render(ui, self.last_result.as_ref(), self.last_error.as_deref());
        });
    }
}

fn truncate_single_line(text: &str, max_chars: usize) -> String {
    let single = text.replace(['\n', '\r'], " ");
    if single.chars().count() <= max_chars {
        single
    } else {
        let mut out: String = single.chars().take(max_chars).collect();
        out.push_str("...");
        out
    }
}
