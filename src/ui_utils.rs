use eframe::egui;
use crate::windows::about::AboutWindow;
use crate::windows::note::NoteWindow;
use crate::windows::kanban::KanbanWindow;

#[derive(Default)]
pub struct FoxBan {
    about: AboutWindow,
    note: NoteWindow,
    kanban: KanbanWindow
}

impl eframe::App for FoxBan {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New project").clicked() {}

                    ui.separator();

                    if ui.button("Save").clicked() {}
                    if ui.button("Save as").clicked() {}

                    ui.separator();

                    if ui.button("Quit").clicked() {
                        ui.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                ui.menu_button("Windows", |ui| {
                    if ui.button("Note").clicked() {
                        self.note.open();
                    }
                    if ui.button("Kanban").clicked() {
                        self.kanban.open();
                    }
                });

                ui.menu_button("Help", |ui| {
                    if ui.button("Help").clicked() {}
                    if ui.button("About").clicked() {
                        self.about.open();
                    }
                });
            });

            self.about.show(ui);
            self.note.show(ui);
            self.kanban.show(ui);

            ui.vertical_centered(|ui| {
                ui.heading("FoxBan");
                ui.label("Your offline kanban editor");
            });
        });
    }
}
