use eframe::egui;

#[derive(Default)]
pub struct NoteWindow {
    open: bool,
    new_markdown: bool,
    text: String
}

impl NoteWindow {
    pub fn open(&mut self) {
        self.open = true;
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        egui::Window::new("Note")
            .open(&mut self.open)
            .show(ui, |ui| {
                ui.set_min_width(400.0);
                ui.set_min_height(500.0);

                egui::MenuBar::new().ui(ui, |ui| {
                    ui.menu_button("Note", |ui| {
                        if ui.button("New note").clicked() {
                            self.text.clear();
                        }
                        if ui.button("Save note").clicked() {
                            self.text.clear();
                        }
                        if ui.button("Save as").clicked() {
                            self.text.clear();
                        }
                        if ui.button("Load note").clicked() {
                            self.text.clear();
                        }
                    });


                    ui.menu_button("Edit", |ui| {
                        if ui.button("Select all").clicked() {
                        }

                        ui.separator();

                        if ui.button("Undo").clicked() {
                            
                        }
                        if ui.button("Redo").clicked() {
                            
                        }
                    });

                    if ui.button("Markdown").clicked() {
                        self.new_markdown = true
                    }
                });

                ui.add_sized(ui.available_size(), egui::TextEdit::multiline(&mut self.text));
            });
    }
}
