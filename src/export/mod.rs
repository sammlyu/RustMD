//! Export engines: Markdown -> HTML / PDF / DOCX, pure Rust, no external tools.

pub mod html;

#[cfg(feature = "export-pdf")]
pub mod pdf;

#[cfg(feature = "export-docx")]
pub mod docx;

use std::path::Path;

use comrak::Options;

/// Shared comrak options for preview + exports (GFM extensions enabled).
pub(crate) fn render_options() -> Options<'static> {
    let mut opts = Options::default();
    opts.extension.table = true;
    opts.extension.strikethrough = true;
    opts.extension.tasklist = true;
    opts.extension.autolink = true;
    opts.extension.footnotes = true;
    opts.render.hardbreaks = false;
    opts.render.github_pre_lang = true;
    opts
}

/// Result of an export operation.
pub type ExportResult = Result<(), String>;

/// Convenience dispatcher used by the UI.
pub fn export(markdown: &str, path: &Path) -> ExportResult {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "html" | "htm" => html::export(markdown, path),
        #[cfg(feature = "export-pdf")]
        "pdf" => pdf::export(markdown, path),
        #[cfg(feature = "export-docx")]
        "docx" => docx::export(markdown, path),
        other => Err(format!("Unsupported export extension: .{other}")),
    }
}
