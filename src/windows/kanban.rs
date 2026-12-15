use eframe::egui;
use egui_markdown::MarkdownLabel;

#[derive(Default)]
pub struct KanbanWindow {
    open: bool,
    columns: Vec<KanbanColumn>,
    tasks: Vec<KanbanTask>
}

#[derive(Default)]
struct KanbanColumn {
    id: u8,
    pub title: String,
}

#[derive(Default)]
struct KanbanTask {
    task_id: u8,
    title: String,
    description: String,
    markdown: bool,
}

impl KanbanWindow {
    pub fn open(&mut self) {
        self.open = true;
    }

    fn column(&mut self, ui: &mut egui::Ui, idx: usize) -> bool {
        let id = self.columns[idx].id;

        let mut is_edit = ui.data_mut(|d| {
            d.get_temp::<bool>(egui::Id::unique(id)).unwrap_or(false)
        });
        let mut remove = false;

        ui.vertical(|ui| {
            ui.group(|ui| {
                ui.set_width(250.0);
                ui.set_height(ui.available_height());
                ui.horizontal_top(|ui| {
                    if is_edit {
                        let response = ui.add(
                            egui::TextEdit::singleline(&mut self.columns[idx].title)
                                .desired_width(ui.available_width() - 60.0),
                        );
                        if response.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter))
                        {
                            is_edit = false;
                            ui.data_mut(|d| d.insert_temp(egui::Id::unique(id), is_edit));
                        }
                    } else {
                        ui.heading(self.columns[idx].title.as_str());
                    }

                    ui.add_space(ui.available_width());

                    ui.menu_button("...", |ui| {
                        if ui.button(if is_edit { "Done" } else { "Edit" }).clicked() {
                            is_edit = !is_edit;
                            ui.data_mut(|d| d.insert_temp(egui::Id::unique(id), is_edit));
                        }
                        if ui.button("Add task").clicked() {
                            self.tasks.push(KanbanTask { task_id: id, title: "# Title".to_string(), description: "Description...".to_string(), markdown: true});
                        }
                        if ui.button("Remove column").clicked() {
                            remove = true;
                        }
                    });
                });

                ui.separator();
                ui.add_space(5.0);

                ui.vertical_centered(|ui| {
                    let mut remove_idx: Option<usize> = None;

                    for i in 0..self.tasks.len() {
                        if self.tasks[i].task_id == id {
                            if Self::task(ui, &mut self.tasks[i]) {
                                remove_idx = Some(i);
                            }
                        }
                    }

                    if let Some(i) = remove_idx {
                        self.tasks.remove(i);
                    }
                });
            });
        });

        remove
    }

    fn task(ui: &mut egui::Ui, task: &mut KanbanTask) -> bool {
        let mut remove = false;

        ui.group(|ui| {
            ui.set_width(ui.available_width());
            ui.vertical(|ui| {
                ui.horizontal_top(|ui| {
                    if task.markdown {
                        MarkdownLabel::new(ui.make_persistent_id("markdown"), &task.title).show(ui);
                        ui.add_space(ui.available_width());
                    } else {
                        ui.text_edit_singleline(&mut task.title);
                    }

                    ui.menu_button("...", |ui| {
                        if ui.button(if !task.markdown {
                                "Convert to markdown"
                            } else {
                                "Convert to editor"
                            })
                            .clicked()
                        {
                            task.markdown = !task.markdown;
                        }

                        if ui.button("Remove task").clicked() {
                            remove = true;
                        }
                    });
                });
                ui.separator();
                ui.add_space(3.0);

                if task.markdown {
                    MarkdownLabel::new(ui.make_persistent_id("markdown"), &task.description).show(ui);
                } else {
                    ui.text_edit_multiline(&mut task.description);
                }
            });
        });

        remove
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        let mut open = self.open;

        egui::Window::new("Kanban")
            .open(&mut open)
            .show(ui, |ui| {
                ui.set_min_width(800.0);
                ui.set_min_height(500.0);

                egui::MenuBar::new().ui(ui, |ui| {
                    ui.menu_button("Kanban", |ui| {
                        if ui.button("New column").clicked() {
                            let n = rand::random_range(0..255);
                            self.columns.push(KanbanColumn {
                                id: n.try_into().unwrap(),
                                title: "Column".to_string()
                            });
                        }
                    });


                    ui.menu_button("Edit", |ui| {
                        if ui.button("Undo").clicked() {
                            
                        }
                        if ui.button("Redo").clicked() {
                            
                        }
                    });
                });

                // Kanban columns
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        let mut remove_idx: Option<usize> = None;

                        for i in 0..self.columns.len() {
                            if self.column(ui, i) {
                                remove_idx = Some(i);
                            }
                        }

                        if let Some(i) = remove_idx {
                            self.columns.remove(i);
                        }
                    });
                });
            });
        self.open = open;
    }
}
