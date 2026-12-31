//! Markdown -> DOCX export using docx-rs (pure Rust, valid OOXML).
//!
//! Maps comrak AST nodes to Word elements: headings, paragraphs with
//! bold/italic/strikethrough/code runs, bullet & numbered lists, code blocks,
//! blockquotes (indented paragraphs), thematic breaks (empty paragraph).

use std::path::Path;

use docx_rs::*;

use super::ExportResult;

pub fn export(markdown: &str, path: &Path) -> ExportResult {
    let arena = typed_arena::Arena::new();
    let tree = comrak::parse_document(&arena, markdown, &super::render_options());

    let mut doc = Docx::new().add_paragraph(
        Paragraph::new()
            .style("Heading1")
            .add_run(Run::new().add_text("RustMD Export")),
    );

    let mut body = Vec::new();
    build_blocks(tree, &mut body);

    for p in body {
        doc = doc.add_paragraph(p);
    }

    let file = std::fs::File::create(path)
        .map_err(|e| format!("Failed to create {}: {e}", path.display()))?;
    let mut writer = std::io::BufWriter::new(file);
    doc.pack(&mut writer)
        .map_err(|e| format!("DOCX pack failed: {e}"))?;
    Ok(())
}

/// Convert a comrak AST node tree into a list of DOCX paragraphs.
fn build_blocks<'a>(node: &'a comrak::nodes::AstNode<'a>, out: &mut Vec<Paragraph>) {
    use comrak::nodes::NodeValue;

    for child in node.children() {
        let data = child.data.borrow();
        match &data.value {
            NodeValue::Heading(h) => {
                let style = match h.level {
                    1 => "Heading1",
                    2 => "Heading2",
                    3 => "Heading3",
                    4 => "Heading4",
                    _ => "Heading5",
                };
                let mut p = Paragraph::new().style(style);
                add_runs(child, &mut p);
                out.push(p);
            }
            NodeValue::Paragraph => {
                let mut p = Paragraph::new();
                add_runs(child, &mut p);
                out.push(p);
            }
            NodeValue::CodeBlock(cb) => {
                let code = &cb.literal;
                for (i, line) in code.lines().enumerate() {
                    let mut p = Paragraph::new().style("CodeBlock");
                    p = p.add_run(Run::new().add_text(line));
                    if i + 1 < code.lines().count() {
                        p = p.add_run(Run::new().add_break(BreakType::TextWrapping));
                    }
                    out.push(p);
                }
            }
            NodeValue::List(list) => {
                let ordered = list.list_type == comrak::nodes::ListType::Ordered;
                for (i, item) in child.children().enumerate() {
                    build_list_item(item, ordered, i as u32 + 1, out);
                }
            }
            NodeValue::BlockQuote => {
                // Indented paragraph(s) to suggest a quote.
                let mut p = Paragraph::new().indent(Some(720), None, None, None);
                add_runs(child, &mut p);
                out.push(p);
            }
            NodeValue::ThematicBreak => {
                out.push(Paragraph::new());
            }
            _ => {}
        }
    }
}

fn build_list_item<'a>(
    item: &'a comrak::nodes::AstNode<'a>,
    ordered: bool,
    num: u32,
    out: &mut Vec<Paragraph>,
) {
    let marker = if ordered {
        format!("{num}. ")
    } else {
        "• ".to_string()
    };
    for child in item.children() {
        let mut p = Paragraph::new();
        p = p.add_run(Run::new().add_text(marker.clone()));
        add_runs(child, &mut p);
        out.push(p);
    }
}

/// Append inline runs (bold/italic/strike/code/links) to a paragraph.
fn add_runs<'a>(node: &'a comrak::nodes::AstNode<'a>, p: &mut Paragraph) {
    use comrak::nodes::NodeValue;

    for child in node.children() {
        let data = child.data.borrow();
        match &data.value {
            NodeValue::Text(s) => {
                let run = Run::new().add_text(s);
                *p = std::mem::replace(p, Paragraph::new()).add_run(run);
            }
            NodeValue::Strong => emit_bold(child, p),
            NodeValue::Emph => emit_italic(child, p),
            NodeValue::Strikethrough => emit_strike(child, p),
            NodeValue::Code(c) => {
                let fonts = RunFonts::new().ascii("Consolas").hi_ansi("Consolas");
                let run = Run::new().fonts(fonts).add_text(&c.literal);
                *p = std::mem::replace(p, Paragraph::new()).add_run(run);
            }
            NodeValue::Link(l) | NodeValue::Image(l) => {
                let label = crate::preview::collect_text(child);
                let text = if l.url.is_empty() {
                    label
                } else {
                    format!("{label} <{}>", l.url)
                };
                let run = Run::new().add_text(text);
                *p = std::mem::replace(p, Paragraph::new()).add_run(run);
            }
            _ => {}
        }
    }
}

fn emit_bold<'a>(node: &'a comrak::nodes::AstNode<'a>, p: &mut Paragraph) {
    use comrak::nodes::NodeValue;
    for child in node.children() {
        let data = child.data.borrow();
        match &data.value {
            NodeValue::Text(s) => {
                let run = Run::new().bold().add_text(s);
                *p = std::mem::replace(p, Paragraph::new()).add_run(run);
            }
            NodeValue::Code(c) => {
                let fonts = RunFonts::new().ascii("Consolas").hi_ansi("Consolas");
                let run = Run::new().bold().fonts(fonts).add_text(&c.literal);
                *p = std::mem::replace(p, Paragraph::new()).add_run(run);
            }
            _ => emit_bold(child, p),
        }
    }
}

fn emit_italic<'a>(node: &'a comrak::nodes::AstNode<'a>, p: &mut Paragraph) {
    use comrak::nodes::NodeValue;
    for child in node.children() {
        let data = child.data.borrow();
        match &data.value {
            NodeValue::Text(s) => {
                let run = Run::new().italic().add_text(s);
                *p = std::mem::replace(p, Paragraph::new()).add_run(run);
            }
            _ => emit_italic(child, p),
        }
    }
}

fn emit_strike<'a>(node: &'a comrak::nodes::AstNode<'a>, p: &mut Paragraph) {
    use comrak::nodes::NodeValue;
    for child in node.children() {
        let data = child.data.borrow();
        match &data.value {
            NodeValue::Text(s) => {
                let run = Run::new().strike().add_text(s);
                *p = std::mem::replace(p, Paragraph::new()).add_run(run);
            }
            _ => emit_strike(child, p),
        }
    }
}
