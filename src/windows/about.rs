use eframe::egui;

#[derive(Default)]
pub struct AboutWindow {
    open: bool,
}

impl AboutWindow {
    pub fn open(&mut self) {
        self.open = true;
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        egui::Window::new("About")
            .open(&mut self.open)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ui, |ui| {
                ui.should_close();
                ui.set_min_width(380.0);
                ui.add_space(4.0);

                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("🦊").size(48.0));
                    // ui.add(
                    //     egui::Image::new(egui::include_image!("../../assets/imgs/Meisam3dfox.png")).max_width(48.0)
                    // );
                    ui.add_space(2.0);
                    ui.heading(egui::RichText::new("FoxBan").size(22.0).strong());
                    ui.label(
                        egui::RichText::new("Version 0.0.1 (build 0.0.0)".to_string()).weak(),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        "A simple, fast kanban board and to-do list\n\
                         for people who just want to get things done.",
                    );
                });

                ui.add_space(4.0);
                ui.separator();

                egui::Grid::new("about_meta")
                    .num_columns(2)
                    .spacing([16.0, 4.0])
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("Developed by").weak());
                        ui.label("Mr-Fox-h");
                        ui.end_row();

                        ui.label(egui::RichText::new("License").weak());
                        ui.label("MIT");
                        ui.end_row();

                        ui.label(egui::RichText::new("Source code").weak());
                        ui.hyperlink_to(
                            "github.com/Mr-Fox-h/foxboard",
                            "https://github.com/Mr-Fox-h/foxban",
                        );
                        ui.end_row();

                        ui.label(egui::RichText::new("Report a bug").weak());
                        ui.hyperlink_to(
                            "github.com/Mr-Fox-h/foxboard/issues",
                            "https://github.com/Mr-Fox-h/foxban/issues",
                        );
                        ui.end_row();
                    });

                ui.separator();

                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("Built with Rust · egui · SQLite")
                            .weak()
                            .small(),
                    );
                    ui.label(
                        egui::RichText::new("© 2026 Mr-Fox-h. Made with care.".to_string())
                            .weak()
                            .small(),
                    );
                    ui.add_space(6.0);
                });

                ui.separator();

                ui.horizontal(|ui| {
                    if ui.button("Copy version").clicked() {
                        ui.ctx().copy_text("FoxBan 0.0.1 (build 0.0.0)".to_string());
                    }
                });
            });
    }
}
