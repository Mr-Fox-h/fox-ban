mod ui_utils;
mod windows;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Fox-Ban",
        options,
        Box::new(|_cc| Ok(Box::<ui_utils::FoxBan>::default())),
    )
}
