// RustMD — Portable WYSIWYG Markdown Editor & Viewer
// Entry point: launches the native egui/eframe application.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::NativeOptions;
use rustmd::app::RustMdApp;

fn main() -> eframe::Result<()> {
    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RustMD — Markdown Editor")
            .with_inner_size([1024.0, 768.0]),
        ..Default::default()
    };

    eframe::run_native(
        "RustMD",
        options,
        Box::new(|cc| {
            // Install a real bold font so **bold** renders visibly heavier
            // than regular text (egui's default Ubuntu-Light has no true
            // bold face; .strong() only fakes it via synthetic emboldening,
            // which is very subtle at small sizes).
            install_bold_font(&cc.egui_ctx);
            Ok(Box::new(RustMdApp::default()))
        }),
    )
}

/// Register Segoe UI (Windows) / system bold faces so `.strong()` text is
/// actually drawn with a bold typeface.
fn install_bold_font(ctx: &egui::Context) {
    use egui::{FontData, FontDefinitions, FontFamily};

    let mut fonts = FontDefinitions::default();

    // Windows system fonts: regular + bold + italic.
    #[cfg(target_os = "windows")]
    {
        const REGULAR: &[u8] = include_bytes!("../assets/SegoeUI-Regular.ttf");
        const BOLD: &[u8] = include_bytes!("../assets/SegoeUI-Bold.ttf");
        const ITALIC: &[u8] = include_bytes!("../assets/SegoeUI-Italic.ttf");
        const BOLD_ITALIC: &[u8] = include_bytes!("../assets/SegoeUI-BoldItalic.ttf");

        fonts.font_data.insert(
            "segoe_regular".to_owned(),
            FontData::from_static(REGULAR).into(),
        );
        fonts.font_data.insert("segoe_bold".to_owned(), FontData::from_static(BOLD).into());
        fonts.font_data.insert("segoe_italic".to_owned(), FontData::from_static(ITALIC).into());
        fonts.font_data.insert(
            "segoe_bold_italic".to_owned(),
            FontData::from_static(BOLD_ITALIC).into(),
        );

        // Primary proportional face: Segoe UI Regular.
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe_regular".to_owned());

        // Bold family: used when RichText::strong() is applied.
        fonts
            .families
            .entry(FontFamily::Name("Bold".into()))
            .or_default()
            .push("segoe_bold".to_owned());

        // Italic family.
        fonts
            .families
            .entry(FontFamily::Name("Italic".into()))
            .or_default()
            .push("segoe_italic".to_owned());

        // Bold-Italic family (for ***text***).
        fonts
            .families
            .entry(FontFamily::Name("BoldItalic".into()))
            .or_default()
            .push("segoe_bold_italic".to_owned());
    }

    ctx.set_fonts(fonts);
}
