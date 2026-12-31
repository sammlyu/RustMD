//! Markdown -> PDF export using printpdf (pure Rust).
//!
//! Renders the comrak AST onto paginated pages using the 14 standard PDF
//! fonts (Helvetica/Courier) — no font embedding, tiny output files.

use std::path::Path;

use printpdf::{BuiltinFont, Mm, PdfDocument};

use super::ExportResult;

const PAGE_W_MM: f32 = 210.0;
const PAGE_H_MM: f32 = 297.0;
const MARGIN_MM: f32 = 20.0;

#[derive(Clone, Copy)]
enum FontKind {
    Regular,
    Bold,
    Mono,
}

pub fn export(markdown: &str, path: &Path) -> ExportResult {
    // Parse with comrak and walk the AST.
    let arena = typed_arena::Arena::new();
    let tree = comrak::parse_document(&arena, markdown, &super::render_options());

    // Create PDF document with first page.
    let (doc, page0, layer0) = PdfDocument::new(
        "RustMD",
        Mm(PAGE_W_MM),
        Mm(PAGE_H_MM),
        "Layer 1",
    );

    let mut ctx = PdfContext {
        doc: &doc,
        current_page: page0,
        current_layer: doc.get_page(page0).get_layer(layer0),
        y_mm: PAGE_H_MM - MARGIN_MM,
        f_regular: doc.add_builtin_font(BuiltinFont::Helvetica).unwrap(),
        f_bold: doc.add_builtin_font(BuiltinFont::HelveticaBold).unwrap(),
        f_mono: doc.add_builtin_font(BuiltinFont::Courier).unwrap(),
    };

    ctx.write_blocks(tree)?;

    let bytes = doc
        .save_to_bytes()
        .map_err(|e| format!("PDF serialization failed: {e}"))?;
    std::fs::write(path, bytes).map_err(|e| format!("Failed to write {}: {e}", path.display()))
}

struct PdfContext<'a> {
    doc: &'a printpdf::PdfDocumentReference,
    current_page: printpdf::PdfPageIndex,
    current_layer: printpdf::PdfLayerReference,
    y_mm: f32,
    f_regular: printpdf::IndirectFontRef,
    f_bold: printpdf::IndirectFontRef,
    f_mono: printpdf::IndirectFontRef,
}

impl<'a> PdfContext<'a> {
    fn ensure_space(&mut self, needed_mm: f32) -> Result<(), String> {
        if self.y_mm - needed_mm < MARGIN_MM {
            let (page_idx, layer_idx) = self.doc.add_page(Mm(PAGE_W_MM), Mm(PAGE_H_MM), "Layer");
            self.current_page = page_idx;
            self.current_layer = self.doc.get_page(page_idx).get_layer(layer_idx);
            self.y_mm = PAGE_H_MM - MARGIN_MM;
        }
        Ok(())
    }

    fn write_text(&mut self, text: &str, size_pt: f32, font_kind: FontKind) -> Result<(), String> {
        if text.is_empty() {
            return Ok(());
        }
        self.ensure_space(size_pt / 72.0 * 25.4 + 2.0)?;
        let y_pdf = PAGE_H_MM - self.y_mm;
        let font = match font_kind {
            FontKind::Regular => &self.f_regular,
            FontKind::Bold => &self.f_bold,
            FontKind::Mono => &self.f_mono,
        };
        self.current_layer
            .use_text(text.to_string(), size_pt, Mm(MARGIN_MM), Mm(y_pdf), font);
        self.y_mm -= size_pt / 72.0 * 25.4 + 2.0;
        Ok(())
    }

    fn write_blocks<'b>(&mut self, node: &'b comrak::nodes::AstNode<'b>) -> Result<(), String> {
        use comrak::nodes::NodeValue;

        for child in node.children() {
            let data = child.data.borrow();
            match &data.value {
                NodeValue::Heading(h) => {
                    let size = match h.level {
                        1 => 20.0,
                        2 => 16.0,
                        3 => 13.5,
                        _ => 12.0,
                    };
                    let text = crate::preview::collect_text(child);
                    self.write_text(&text, size, FontKind::Bold)?;
                    self.y_mm -= 3.0;
                }
                NodeValue::Paragraph => {
                    let text = crate::preview::collect_text(child);
                    let size = 10.5;
                    for line in wrap(&text, 90) {
                        self.write_text(&line, size, FontKind::Regular)?;
                    }
                    self.y_mm -= 2.0;
                }
                NodeValue::CodeBlock(cb) => {
                    let code = &cb.literal;
                    for line in code.lines() {
                        self.write_text(line, 9.0, FontKind::Mono)?;
                    }
                    self.y_mm -= 2.0;
                }
                NodeValue::List(_) => {
                    self.write_blocks(child)?;
                }
                NodeValue::Item(_) => {
                    self.ensure_space(5.0)?;
                    self.current_layer.use_text(
                        "  • ".to_string(),
                        10.5,
                        Mm(MARGIN_MM),
                        Mm(PAGE_H_MM - self.y_mm),
                        &self.f_regular,
                    );
                    self.write_blocks(child)?;
                    self.y_mm -= 1.0;
                }
                NodeValue::ThematicBreak => {
                    self.ensure_space(6.0)?;
                    // For MVP, skip line drawing (printpdf line API is limited).
                    // Just add vertical space.
                    self.y_mm -= 6.0;
                }
                _ => {}
            }
        }
        Ok(())
    }
}

/// Simple word wrap at `max_chars`.
fn wrap(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        if cur.len() + word.len() + 1 > max_chars && !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(word);
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}
