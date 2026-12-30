use eframe::egui;

const ERROR_MESSAGE: &[&str] = &[
    "You cannot open \'note\' window.\nPlease open or create project first.",
    "You cannot open \'Kanban\' window.\nPlease open or create project first.",
    "You cannot create \'project\'.\nPlease enter a name for the project.",
];

#[derive(Default)]
pub struct ErrorWindow {
    open: bool,
    message: String,
}

impl ErrorWindow {
    pub fn open(&mut self) {
        self.open = true;
    }

    pub fn error_message(&mut self, err_for: usize) {
        self.message = ERROR_MESSAGE[err_for].to_string();
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        if self.open {
            egui::Modal::new(egui::Id::unique("project_window")).show(ui, |ui| {
                ui.set_width(300.0);

                ui.vertical_centered(|ui| {
                    ui.heading("⚠ Attention ⚠");

                    ui.add_space(5.0);

                    ui.label(self.message.to_string());

                    ui.separator();

                    if ui.button("Ok").clicked() {
                        self.open = false;
                    }
                });
            });
        }
    }
}
