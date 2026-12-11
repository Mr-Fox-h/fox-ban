use eframe::egui;

pub struct NoteWindow {
    open: bool,
    markdown: bool,
    text: String
}

impl Default for NoteWindow {
    fn default() -> Self {
        Self { open: false, markdown: false, text: "".to_string() }
    }
}

impl NoteWindow {
    pub fn open(&mut self) {
        self.open = true;
    }

    fn markdown_convertor(&mut self, ui: &mut egui::Ui) {
        for line in self.text.lines() {
            if line.to_lowercase().contains("#") {
                let parts = line.split("# ");
                let mut whole_line: String = String::new();

                for part in parts {
                    whole_line += part;
                }

                ui.heading(whole_line);
            } else if line.to_lowercase().contains("---") {
                ui.separator();
            } else {
                ui.label(line);
            }
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        let mut open = self.open;
        egui::Window::new("Note")
            .open(&mut open)
            .show(ui, |ui| {
                ui.set_min_width(400.0);
                ui.set_min_height(500.0);

                egui::MenuBar::new().ui(ui, |ui| {
                    ui.menu_button("Note", |ui| {
                        if ui.button("New note").clicked() {
                            self.text.clear();
                        }
                        if ui.button("Save note").clicked() {
                        }
                        if ui.button("Save as").clicked() {
                        }
                        if ui.button("Load note").clicked() {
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

                    if ui.button(if !self.markdown {"Markdown"} else {"Editor"}).clicked() {
                        self.markdown = !self.markdown
                    }
                });

                if self.markdown {
                    self.markdown_convertor(ui);
                } else {
                    ui.add_sized(ui.available_size(), egui::TextEdit::multiline(&mut self.text));
                }
            });
        self.open = open;
    }
}
