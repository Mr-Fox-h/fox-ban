use eframe::egui;
use egui_markdown::MarkdownLabel;

pub struct NoteWindow {
    open: bool,
    markdown: bool,
    text: String,
}

impl Default for NoteWindow {
    fn default() -> Self {
        Self {
            open: false,
            markdown: false,
            text: "".to_string(),
        }
    }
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
                ui.set_min_height(400.0);

                egui::MenuBar::new().ui(ui, |ui| {
                    ui.menu_button("Note", |ui| {
                        if ui.button("New note").clicked() {
                            self.text.clear();
                        }
                        if ui.button("Save note").clicked() {}
                        if ui.button("Save as").clicked() {}
                        if ui.button("Load note").clicked() {}
                    });

                    ui.menu_button("Edit", |ui| {
                        if ui.button("Select all").clicked() {}

                        ui.separator();

                        if ui.button("Undo").clicked() {}
                        if ui.button("Redo").clicked() {}
                    });

                    if ui
                        .button(if !self.markdown {
                            "Convert to Markdown"
                        } else {
                            "Switch to Editor"
                        })
                        .clicked()
                    {
                        self.markdown = !self.markdown
                    }
                });

                if self.markdown {
                    MarkdownLabel::new(ui.make_persistent_id("markdown"), &self.text).show(ui);
                } else {
                    ui.add_sized(
                        ui.available_size(),
                        egui::TextEdit::multiline(&mut self.text),
                    );
                }
            });
    }
}
