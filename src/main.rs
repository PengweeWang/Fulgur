//! Fulgur Viewer – a fast image viewer built with egui.
//!
//! Supports PNG, JPEG, GIF (animated), WebP, BMP, TIFF, ICO, AVIF, and SVG.
//! Files can be opened via command line argument or by drag‑drop.
//!
//! `windows_subsystem = "windows"` hides the console window; the application
//! runs as a pure GUI process. Command line arguments still work (Windows
//! passes them to the process regardless of subsystem).

#![windows_subsystem = "windows"]

mod app;
mod image_loader;

use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let image_path = if args.len() > 1 {
        let p = PathBuf::from(&args[1]);
        if p.exists() { Some(p) } else { None }
    } else {
        None
    };

    let app = app::FulgurApp::new(image_path);
    let icon = load_window_icon();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([400.0, 300.0])
            .with_title("Fulgur Viewer")
            .with_icon(icon),
        ..Default::default()
    };

    if let Err(e) = eframe::run_native(
        "Fulgur Viewer",
        options,
        Box::new(|cc| {
            setup_fonts(cc);
            Box::new(app)
        }),
    ) {
        eprintln!("Fulgur Viewer 遇到错误: {}", e);
    }
}

/// Configure egui fonts to support CJK characters by loading a system Chinese
/// font from the Windows Fonts directory as a fallback.
fn setup_fonts(cc: &eframe::CreationContext<'_>) {
    let mut fonts = egui::FontDefinitions::default();

    // Candidate Chinese fonts on Windows, in preference order.
    // `msyh.ttc` = Microsoft YaHei (most modern, on all Chinese Windows).
    // `simhei.ttf` = SimHei (widely available fallback).
    const CANDIDATES: &[(&str, &str)] = &[
        ("Microsoft YaHei", r"C:\Windows\Fonts\msyh.ttc"),
        ("Microsoft YaHei", r"C:\Windows\Fonts\msyh.ttf"),
        ("SimHei", r"C:\Windows\Fonts\simhei.ttf"),
        ("SimSun", r"C:\Windows\Fonts\simsun.ttc"),
    ];

    for (name, path) in CANDIDATES {
        if let Ok(data) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_string(), egui::FontData::from_owned(data));
            // Insert as the *first* fallback so CJK glyphs are found before
            // other fallback fonts like emoji fonts.
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, name.to_string());
            // Also add to Monospace so code-looking text can show Chinese too.
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .insert(0, name.to_string());
            break;
        }
    }

    cc.egui_ctx.set_fonts(fonts);
}

/// Load the embedded `logo.ico` and convert it to `egui::IconData`
/// so the window title bar and taskbar show the correct icon.
fn load_window_icon() -> egui::IconData {
    const ICO_DATA: &[u8] = include_bytes!("../logo.ico");

    // Use the `image` crate to decode ICO and extract RGBA pixels.
    let img = match image::load_from_memory(ICO_DATA) {
        Ok(img) => img.into_rgba8(),
        Err(_) => return egui::IconData::default(),
    };

    let (w, h) = img.dimensions();
    egui::IconData {
        width: w,
        height: h,
        rgba: img.into_raw(),
    }
}
