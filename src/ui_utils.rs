use crate::windows::about::AboutWindow;
use crate::windows::error::ErrorWindow;
use crate::windows::kanban::KanbanWindow;
use crate::windows::new_project::NewProjectWindow;
use crate::windows::note::NoteWindow;
use crate::windows::open_project::OpenProjectWindow;
use eframe::egui;

#[derive(Default)]
pub struct FoxBan {
    error: ErrorWindow,
    about: AboutWindow,
    note: NoteWindow,
    kanban: KanbanWindow,
    new_project: NewProjectWindow,
    open_project: OpenProjectWindow,
}

impl eframe::App for FoxBan {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New project").clicked() {
                        self.new_project.open();
                    }

                    if ui.button("Open project").clicked() {
                        self.open_project.open();
                    }

                    ui.separator();

                    if ui.button("Save all").clicked() {}

                    ui.separator();

                    if ui.button("Quit").clicked() {
                        ui.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                ui.menu_button("Windows", |ui| {
                    if ui.button("Note").clicked() {
                        if self.new_project.ready_to_use || self.open_project.ready_to_use {
                            self.note.open();
                        } else {
                            self.error.open();
                            self.error.error_message(0);
                        }
                    }
                    if ui.button("Kanban").clicked() {
                        if self.new_project.ready_to_use || self.open_project.ready_to_use {
                            self.kanban.open();
                        } else {
                            self.error.open();
                            self.error.error_message(1);
                        }
                    }
                });

                ui.menu_button("Help", |ui| {
                    if ui.button("Help").clicked() {}
                    if ui.button("About").clicked() {
                        self.about.open();
                    }
                });

                ui.add_space(ui.available_width() - 95.0);

                egui::Frame::group(ui.style())
                    .corner_radius(egui::CornerRadius::same(16))
                    .show(ui, |ui| {
                        egui::widgets::global_theme_preference_buttons(ui);
                    });
            });

            self.error.show(ui);
            self.new_project.show(ui);
            self.open_project.show(ui);
            self.about.show(ui);
            self.note.show(ui);
            self.kanban.show(ui);

            ui.vertical_centered(|ui| {
                let content_h = ui.text_style_height(&egui::TextStyle::Heading)
                    + ui.spacing().item_spacing.y
                    + ui.text_style_height(&egui::TextStyle::Body);

                ui.add_space(((ui.available_height() - content_h) * 0.5).max(0.0));

                ui.heading("FoxBan");
                ui.label("Powered by Egui");
            });

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Max), |ui| {
                ui.add(
                    egui::Image::new(egui::include_image!("../assets/bg.svg"))
                        .fit_to_exact_size(egui::vec2(1920.0, 1080.0))
                        .maintain_aspect_ratio(true),
                );
            });
        });
    }
}
