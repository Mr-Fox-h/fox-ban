use eframe::egui;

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
pub struct ProjectWindow {
    open: bool,
    project_name: String,
    selected: Option<usize>,
    selected_path: std::path::PathBuf,
}

impl ProjectWindow {
    pub fn open(&mut self) {
        self.open = true;
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        if self.open {
            egui::Modal::new(egui::Id::unique("project_window")).show(ui, |ui| {
                ui.set_width(500.0);

                ui.vertical_centered(|ui| {
                    let content_h = ui.text_style_height(&egui::TextStyle::Heading)
                        + ui.spacing().item_spacing.x
                        + ui.text_style_height(&egui::TextStyle::Body);

                    ui.horizontal_top(|ui| {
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

                        let mut new_selection = self.selected;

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

                                            self.selected_path = match new_selection {
                                                Some(0) => "~/".to_string().into(),
                                                Some(1) => "~/Desktop/".to_string().into(),
                                                Some(2) => "~/Documents/".to_string().into(),
                                                Some(3) => "~/Downloads/".to_string().into(),
                                                Some(4) => "~/Pictures/".to_string().into(),
                                                Some(5) => "~/Music/".to_string().into(),
                                                Some(6) => "~/Videos/".to_string().into(),
                                                Some(7) => "/".to_string().into(),
                                                _ => "~/".to_string().into(),
                                            };
                                        }
                                    });
                                }
                            });
                        self.selected = new_selection;
                    });
                    ui.group(|ui| {
                        ui.set_width(500.0);
                    });
                });

                ui.add_space(5.0);

                ui.horizontal_top(|ui| {
                    if ui.button("Close").clicked() {
                        self.open = false;
                    }

                    if ui.button("Confirm").clicked() {
                        self.open = false;
                    }
                });
            });
        }
    }
}
