use eframe::egui;
use serde::Deserialize;
use std::fs::DirEntry;

const ITEMS: &[&str] = &[
    "Home",
    "Desktop",
    "Documents",
    "Downloads",
    "Pictures",
    "Music",
    "Videos",
    "/",
];

#[derive(Default)]
pub struct OpenProjectWindow {
    open: bool,
    project_name: String,
    selected: Option<usize>,
    selected_path: std::path::PathBuf,
    pub ready_to_use: bool,
    entries: Vec<DirEntry>,
    history: Vec<std::path::PathBuf>,
}

#[derive(Deserialize, Debug)]
struct Setup {
    project_name: String,
}

impl OpenProjectWindow {
    pub fn open(&mut self) {
        self.open = true;
    }

    fn load_dir(&mut self, path: std::path::PathBuf) {
        self.selected_path = path;
        self.entries = std::fs::read_dir(&self.selected_path)
            .map(|rd| rd.filter_map(Result::ok).collect())
            .unwrap_or_default();
    }

    fn navigate_to(&mut self, path: std::path::PathBuf) {
        self.history.push(self.selected_path.clone());
        self.load_dir(path);
    }

    fn go_back(&mut self) {
        if let Some(prev) = self.history.pop() {
            if !prev.as_os_str().is_empty() {
                self.load_dir(prev);
            }
        }
    }

    fn home() -> std::path::PathBuf {
        dirs::home_dir().unwrap_or_else(|| std::path::PathBuf::from("/"))
    }

    fn open_project_structure_directory(&mut self) {
        let full_path = self.selected_path.join(&self.project_name);

        let project_entry = std::fs::read_dir(&full_path)
            .ok()
            .and_then(|rd| {
                rd.filter_map(Result::ok)
                    .find(|e| e.file_type().map(|ft| ft.is_file()).unwrap_or(false))
            })
            .expect("Error: no project file found in directory");

        let contents = std::fs::read_to_string(project_entry.path())
            .expect("Error: cannot read the project file");

        let setup: Setup =
            serde_json::from_str(&contents).expect("Error: cannot parse the project file as JSON");

        if !String::is_empty(&setup.project_name) {
            self.ready_to_use = true;
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        if self.open {
            egui::Modal::new(egui::Id::unique("project_window")).show(ui, |ui| {
                ui.set_width(500.0);

                ui.vertical_centered(|ui| {
                    let content_h = ui.text_style_height(&egui::TextStyle::Heading)
                        + ui.spacing().item_spacing.x
                        + ui.text_style_height(&egui::TextStyle::Body);

                    ui.add_space(5.0);

                    ui.horizontal_top(|ui| {
                        ui.horizontal_top(|ui| {
                            if ui.button("‹").clicked() {
                                self.go_back();
                            }

                            ui.heading("Open Project")
                        });

                        ui.add_space(((ui.available_width() - content_h) * 0.5).max(0.0));

                        ui.add(
                            egui::TextEdit::singleline(&mut self.project_name)
                                .hint_text("Project name"),
                        );
                    });
                });

                ui.add_space(5.0);

                ui.horizontal_top(|ui| {
                    ui.group(|ui| {
                        ui.set_width(150.0);
                        ui.set_height(300.0);

                        let mut new_selection = self.selected;
                        let mut pending_nav: Option<std::path::PathBuf> = None;

                        egui_extras::TableBuilder::new(ui)
                            .striped(true)
                            .sense(egui::Sense::click())
                            .column(egui_extras::Column::remainder())
                            .body(|mut body| {
                                for (index, item) in ITEMS.iter().enumerate() {
                                    let is_selected = self.selected == Some(index);

                                    body.row(30.0, |mut row| {
                                        row.set_selected(is_selected);

                                        if row
                                            .col(|ui| {
                                                ui.label(*item);
                                            })
                                            .1
                                            .clicked()
                                        {
                                            new_selection = Some(index);

                                            pending_nav = Some(match index {
                                                0 => Self::home(),
                                                1 => Self::home().join("Desktop"),
                                                2 => Self::home().join("Documents"),
                                                3 => Self::home().join("Downloads"),
                                                4 => Self::home().join("Pictures"),
                                                5 => Self::home().join("Music"),
                                                6 => Self::home().join("Videos"),
                                                7 => std::path::PathBuf::from("/"),
                                                _ => Self::home(),
                                            });
                                        }
                                    });
                                }
                            });
                        self.selected = new_selection;

                        if let Some(path) = pending_nav {
                            self.navigate_to(path);
                        }
                    });
                    ui.group(|ui| {
                        ui.set_width(500.0);
                        ui.set_height(300.0);

                        let mut open_dir: Option<std::path::PathBuf> = None;

                        if self.entries.is_empty() {
                            ui.centered_and_justified(|ui| {
                                ui.heading("No Folder");
                            });
                        }

                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                egui_extras::TableBuilder::new(ui)
                                    .striped(true)
                                    .sense(egui::Sense::click())
                                    .column(egui_extras::Column::auto().resizable(true))
                                    .column(egui_extras::Column::remainder())
                                    .body(|mut body| {
                                        for (index, entry) in self.entries.iter().enumerate() {
                                            let name =
                                                entry.file_name().to_string_lossy().into_owned();
                                            let is_dir = entry
                                                .file_type()
                                                .map(|ft| ft.is_dir())
                                                .unwrap_or(false);

                                            body.row(30.0, |mut row| {
                                                let i = index + 1;

                                                row.col(|ui| {
                                                    ui.label(format!("{i}"));
                                                });

                                                let clicked = row
                                                    .col(|ui| {
                                                        if is_dir {
                                                            ui.label(format!("📁 {name}"));
                                                        } else {
                                                            ui.label(format!("📄 {name}"));
                                                        }
                                                    })
                                                    .1
                                                    .double_clicked();

                                                if clicked && is_dir {
                                                    open_dir = Some(entry.path());
                                                } else {
                                                }
                                            });
                                        }
                                    });
                            });

                        if let Some(path) = open_dir {
                            self.navigate_to(path);
                        }
                    });
                });

                ui.add_space(10.0);

                ui.horizontal_top(|ui| {
                    if ui.button("Cancel").clicked() {
                        self.open = false;
                    }

                    ui.add_space(ui.available_width() - 65.0);

                    if ui.button("Confirm").clicked() {
                        self.open_project_structure_directory();
                        self.open = false;
                    }
                });
            });
        }
    }
}
