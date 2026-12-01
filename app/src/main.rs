#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod app;
mod css;
mod data;
mod doc;
mod emmet;
mod fonts;
mod highlight;
mod html;
mod i18n;
mod preview;
mod settings;
mod tools;
mod ui_dialogs;
mod ui_main;
mod ui_panels;

use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let mut screenshot: Option<PathBuf> = None;
    let mut files: Vec<PathBuf> = vec![];
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--check-glyphs" {
            // developer aid: list characters the installed fonts can't draw
            let list = args.next().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
            let ctx = egui::Context::default();
            fonts::install(&ctx);
            let _ = ctx.run(Default::default(), |_| {});
            let missing: String = ctx.fonts(|f| {
                list.chars().filter(|c| !c.is_whitespace() && !f.has_glyph(&egui::FontId::proportional(14.0), *c)).collect()
            });
            println!("missing: {missing}");
            return Ok(());
        }
        if a == "--export-icon" {
            // packaging aid: write the app icon as a 512 px PNG
            if let Some(p) = args.next() {
                let ic = app::app_icon_sized(512);
                if let Some(img) = image::RgbaImage::from_raw(ic.width, ic.height, ic.rgba) {
                    let _ = img.save(p);
                }
            }
            return Ok(());
        }
        if a == "--screenshot" {
            screenshot = args.next().map(PathBuf::from);
        } else if !a.starts_with("--") {
            files.push(PathBuf::from(a));
        }
    }
    let icon = app::app_icon();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Zahualli Web Studio")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([900.0, 560.0])
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "Zahualli Web Studio",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, screenshot, files)))),
    )
}
