use eframe::egui;

#[derive(Default)]
pub struct KanbanWindow {
    open: bool,
}


impl KanbanWindow {
    pub fn open(&mut self) {
        self.open = true;
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        egui::Window::new("Kanban")
            .open(&mut self.open)
            .show(ui, |ui| {
                ui.set_min_width(600.0);
                ui.set_min_height(400.0);

                egui::MenuBar::new().ui(ui, |ui| {
                    ui.menu_button("Kanban", |ui| {
                        if ui.button("New column").clicked() {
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
                });

            });
    }
}
