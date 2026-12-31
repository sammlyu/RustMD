//! Application state, toolbar, view modes (Code / Preview / Split), file handling.
//!
//! Milestone 1 (MVP): open / edit / save `.md` files with a Code & Preview toggle.

use std::path::{Path, PathBuf};

use egui::{Context, Ui};

use crate::export::render_options;
use crate::preview::render_markdown;

/// Which pane layout is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ViewMode {
    /// Markdown source editor only.
    Code,
    /// Rendered preview only.
    Preview,
    /// Synchronized split: source left, preview right.
    Split,
}

impl Default for ViewMode {
    fn default() -> Self {
        Self::Code
    }
}

/// Serialized state persisted next to the executable (portability requirement).
#[derive(Debug, serde::Serialize, serde::Deserialize, Default)]
struct PersistedState {
    view_mode: ViewMode,
    dark_theme: bool,
    last_dir: Option<PathBuf>,
}

pub struct RustMdApp {
    /// Markdown source being edited.
    text: String,
    /// Currently loaded file, if any.
    path: Option<PathBuf>,
    dirty: bool,

    mode: ViewMode,
    dark: bool,

    /// Settings file next to the exe.
    config_path: PathBuf,
    last_dir: Option<PathBuf>,

    /// One-shot status message shown in the status bar.
    status: Option<String>,

    /// Deferred actions requested from the toolbar / shortcuts.
    request_open: bool,
    request_save_as: bool,
    request_new: bool,
    /// Toolbar formatting actions applied to the editor selection next frame.
    pending_wrap: Option<(&'static str, &'static str, &'static str)>,
    pending_insert: Option<String>,
}

impl Default for RustMdApp {
    fn default() -> Self {
        let config_path = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("rustmd.toml")))
            .unwrap_or_else(|| PathBuf::from("rustmd.toml"));

        let persisted = load_config(&config_path);

        Self {
            text: default_document(),
            path: None,
            dirty: false,
            mode: persisted.view_mode,
            dark: persisted.dark_theme,
            config_path,
            last_dir: persisted.last_dir,
            status: None,
            request_open: false,
            request_save_as: false,
            request_new: false,
            pending_wrap: None,
            pending_insert: None,
        }
    }
}

impl RustMdApp {
    // ---------------------------------------------------------------- config

    fn save_config(&self) {
        let state = PersistedState {
            view_mode: self.mode,
            dark_theme: self.dark,
            last_dir: self.last_dir.clone(),
        };
        if let Ok(s) = toml::to_string_pretty(&state) {
            let _ = std::fs::write(&self.config_path, s);
        }
    }

    /// Call once per frame after the UI pass to apply the visual theme.
    pub fn apply_theme(&self, ctx: &Context) {
        let mut visuals = if self.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        // Slightly warmer editor background for readability.
        visuals.panel_fill = if self.dark {
            egui::Color32::from_rgb(24, 26, 30)
        } else {
            egui::Color32::from_rgb(250, 250, 248)
        };
        ctx.set_visuals(visuals);
    }

    // ------------------------------------------------------------- markdown

    /// Mark the document dirty. Preview rendering is implicit: `preview_ui`
    /// parses `self.text` on demand each frame (comrak is fast).
    fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    // -------------------------------------------------------------- file ops

    fn open_file(&mut self, path: &Path) {
        match std::fs::read_to_string(path) {
            Ok(text) => {
                self.text = text;
                self.path = Some(path.to_path_buf());
                self.dirty = false;
                self.last_dir = path.parent().map(|p| p.to_path_buf());
                self.status = Some(format!("Opened {}", path.display()));
            }
            Err(e) => {
                self.status = Some(format!("Failed to open {}: {e}", path.display()));
            }
        }
    }

    fn save_file(&mut self, path: &Path) -> bool {
        match std::fs::write(path, self.text.as_bytes()) {
            Ok(()) => {
                self.path = Some(path.to_path_buf());
                self.dirty = false;
                self.last_dir = path.parent().map(|p| p.to_path_buf());
                self.save_config();
                self.status = Some(format!("Saved {}", path.display()));
                true
            }
            Err(e) => {
                self.status = Some(format!("Failed to save: {e}"));
                false
            }
        }
    }

    fn open_dialog(&mut self) {
        let dir = self.last_dir.clone().unwrap_or_else(|| ".".into());
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Markdown", &["md", "markdown", "txt"])
            .set_directory(dir)
            .pick_file()
        {
            self.open_file(&path);
        }
    }

    fn save_dialog(&mut self) {
        if let Some(path) = self.path.clone() {
            self.save_file(&path);
            return;
        }
        self.save_as_dialog();
    }

    fn save_as_dialog(&mut self) {
        let dir = self.last_dir.clone().unwrap_or_else(|| ".".into());
        let suggested = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("untitled.md")
            .to_string();
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Markdown", &["md"])
            .set_file_name(suggested)
            .set_directory(dir)
            .save_file()
        {
            self.save_file(&path);
        }
    }

    fn new_document(&mut self) {
        if !self.maybe_prompt_save() {
            return;
        }
        self.text = default_document();
        self.path = None;
        self.dirty = false;
        self.status = Some("New document".into());
    }

    /// Returns true if it's safe to proceed (no unsaved changes, or the user
    /// chose to save or discard). Runs a blocking native dialog.
    fn maybe_prompt_save(&mut self) -> bool {
        if !self.dirty {
            return true;
        }
        match rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Warning)
            .set_title("Unsaved changes")
            .set_description("You have unsaved changes. Save before continuing?")
            .set_buttons(rfd::MessageButtons::YesNoCancel)
            .show()
        {
            rfd::MessageDialogResult::Yes => {
                self.save_dialog();
                !self.dirty // true if save succeeded
            }
            rfd::MessageDialogResult::No => true,
            _ => false,
        }
    }

    // -------------------------------------------------------------------- ui

    pub fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.apply_theme(ctx);
        self.shortcuts(ctx);

        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            self.toolbar(ui);
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if let Some(msg) = &self.status {
                    ui.colored_label(egui::Color32::GRAY, msg);
                    self.status = None; // one-shot
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let dirty = if self.dirty { " ●unsaved" } else { "" };
                    let name = self
                        .path
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "untitled.md".into());
                    ui.label(format!("{name}{dirty}"));
                });
            });
        });

        match self.mode {
            ViewMode::Code => self.code_pane(ctx),
            ViewMode::Preview => self.preview_pane(ctx),
            ViewMode::Split => self.split_pane(ctx),
        }
    }

    fn toolbar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button("📄 New").clicked() {
                self.request_new = true;
            }
            if ui.button("📂 Open").clicked() {
                self.request_open = true;
            }
            if ui.button("💾 Save").clicked() {
                self.save_dialog();
            }
            if ui.button("Save As…").clicked() {
                self.request_save_as = true;
            }

            ui.separator();

            ui.selectable_value(&mut self.mode, ViewMode::Code, "Code");
            ui.selectable_value(&mut self.mode, ViewMode::Preview, "Preview");
            ui.selectable_value(&mut self.mode, ViewMode::Split, "Split");

            ui.separator();

            let mut dark = self.dark;
            if ui.toggle_value(&mut dark, "🌙 Dark").changed() {
                self.dark = dark;
                self.save_config();
            }

            ui.separator();

            if ui
                .button("B")
                .on_hover_text("Bold (Ctrl+B)")
                .clicked()
            {
                self.pending_wrap = Some(("**", "**", "bold text"));
            }
            if ui
                .button("I")
                .on_hover_text("Italic (Ctrl+I)")
                .clicked()
            {
                self.pending_wrap = Some(("*", "*", "italic text"));
            }
            if ui.button("<S>").on_hover_text("Strikethrough").clicked() {
                self.pending_wrap = Some(("~~", "~~", "strikethrough"));
            }
            if ui.button("🔗").on_hover_text("Link (Ctrl+K)").clicked() {
                self.pending_wrap = Some(("[](", ")", "https://"));
            }
            if ui.button("```").on_hover_text("Code block").clicked() {
                self.pending_insert = Some("\n```\ncode\n```\n".into());
            }
            if ui.button("☑").on_hover_text("Task list item").clicked() {
                self.pending_insert = Some("\n- [ ] task\n".into());
            }
        });
    }

    fn code_pane(&mut self, ctx: &Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            self.editor_ui(ui);
        });
    }

    fn preview_pane(&mut self, ctx: &Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("preview_scroll")
                .show(ui, |ui| {
                    self.preview_ui(ui);
                });
        });
    }

    fn split_pane(&mut self, ctx: &Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            // Use explicit half-width columns instead of horizontal_top +
            // desired_width(INFINITY), which caused the preview pane to be
            // squeezed to near-zero width (text wrapped one character per line).
            let half = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
            ui.columns(2, |columns| {
                columns[0].set_width(half);
                self.editor_ui(&mut columns[0]);

                columns[1].set_width(half);
                egui::ScrollArea::vertical()
                    .id_salt("preview_scroll_split")
                    .show(&mut columns[1], |ui| {
                        self.preview_ui(ui);
                    });
            });
        });
    }

    /// Markdown source editor (Code mode & Split mode left pane).
    fn editor_ui(&mut self, ui: &mut Ui) {
        // Take the text temporarily to avoid borrow conflicts.
        let mut text = std::mem::take(&mut self.text);
        let text_edit = egui::TextEdit::multiline(&mut text)
            .font(egui::TextStyle::Monospace)
            .code_editor()
            .desired_width(f32::INFINITY);

        let resp = ui.add(text_edit);
        if resp.changed() {
            self.mark_dirty();
        }

        // Apply toolbar formatting requests.
        if let Some((prefix, suffix, placeholder)) = self.pending_wrap.take() {
            let at = text.len();
            apply_wrap(&mut text, prefix, suffix, placeholder, (at, at));
            self.mark_dirty();
        }
        if let Some(snippet) = self.pending_insert.take() {
            let at = text.len();
            apply_insert(&mut text, &snippet, at);
            self.mark_dirty();
        }

        self.text = text;
    }

    /// Rendered preview pane: parses the source with comrak and lays out the
    /// resulting blocks with egui (headings, paragraphs, lists, code, quotes,
    /// tables, task lists, inline emphasis, links).
    fn preview_ui(&mut self, ui: &mut Ui) {
        render_markdown(ui, &self.text, &render_options());
    }

    fn shortcuts(&mut self, ctx: &Context) {
        // File operations.
        ctx.input(|i| {
            let cmd = i.modifiers.command;
            if cmd && i.key_pressed(egui::Key::O) {
                self.request_open = true;
            }
            if cmd && i.key_pressed(egui::Key::S) {
                if self.path.is_some() {
                    self.save_dialog();
                } else {
                    self.request_save_as = true;
                }
            }
            if cmd && i.key_pressed(egui::Key::N) {
                self.request_new = true;
            }
        });

        if self.request_open {
            self.request_open = false;
            if self.maybe_prompt_save() {
                self.open_dialog();
            }
        }
        if self.request_save_as {
            self.request_save_as = false;
            self.save_as_dialog();
        }
        if self.request_new {
            self.request_new = false;
            self.new_document();
        }

        // Inline formatting shortcuts.
        ctx.input(|i| {
            let cmd = i.modifiers.command;
            if cmd && i.key_pressed(egui::Key::B) {
                self.pending_wrap = Some(("**", "**", "bold text"));
            }
            if cmd && i.key_pressed(egui::Key::I) {
                self.pending_wrap = Some(("*", "*", "italic text"));
            }
            if cmd && i.key_pressed(egui::Key::K) {
                self.pending_wrap = Some(("[](", ")", "https://"));
            }
        });
    }
}

impl eframe::App for RustMdApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.update(ctx, frame);
    }
}

// ====================================================================== helpers

fn default_document() -> String {
    "# Welcome to RustMD\n\n\
A **fast**, *portable*, pure-Rust markdown editor.\n\n\
- [x] Open & edit `.md` files\n\
- [ ] Live preview\n\
- [ ] Export to HTML / PDF / DOCX\n\n\
```rust\nfn main() {\n    println!(\"Hello, RustMD!\");\n}\n```\n\n\
> Tip: use the toolbar or Ctrl+N / Ctrl+O / Ctrl+S shortcuts.\n"
        .to_string()
}

fn load_config(path: &Path) -> PersistedState {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| toml::from_str(&s).ok())
        .unwrap_or_default()
}

/// Wrap the selection `sel` (byte offsets, clamped) with prefix/suffix, or
/// insert a placeholder when there is no selection.
fn apply_wrap(
    text: &mut String,
    prefix: &str,
    suffix: &str,
    placeholder: &str,
    sel: (usize, usize),
) {
    let (start, end) = (sel.0.min(text.len()), sel.1.min(text.len()));
    let (start, end) = (start.min(end), end);
    let has_sel = end > start;
    let body = if has_sel { &text[start..end] } else { placeholder };
    let replacement = format!("{prefix}{body}{suffix}");
    text.replace_range(start..end, &replacement);
}

/// Insert `snippet` at byte offset `at` (clamped).
fn apply_insert(text: &mut String, snippet: &str, at: usize) {
    let at = at.min(text.len());
    text.insert_str(at, snippet);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_selection_replaces_range() {
        let mut t = String::from("hello world");
        apply_wrap(&mut t, "**", "**", "bold", (6, 11));
        assert_eq!(t, "hello **world**");
    }

    #[test]
    fn wrap_no_selection_inserts_placeholder() {
        let mut t = String::from("");
        apply_wrap(&mut t, "**", "**", "bold", (0, 0));
        assert_eq!(t, "**bold**");
    }

    #[test]
    fn insert_at_clamped_offset() {
        let mut t = String::from("ab");
        apply_insert(&mut t, "X", 99);
        assert_eq!(t, "abX");
    }

    #[test]
    fn default_document_renders() {
        let html = comrak::markdown_to_html(&default_document(), &render_options());
        assert!(html.contains("<h1>"));
        assert!(html.contains("<strong>"));
    }
}
