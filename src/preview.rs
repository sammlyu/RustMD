//! Render Markdown to egui widgets using the comrak AST.
//!
//! Supports: headings, paragraphs, blockquotes, fenced/indented code blocks,
//! ordered/unordered/task lists, thematic breaks, and inline emphasis
//! (bold, italic, strikethrough, inline code, links, images).
//!
//! Inline runs are rendered with REAL typefaces (Segoe UI Regular/Bold/Italic/
//! BoldItalic, registered in main.rs) because egui's synthetic `.strong()`
//! emboldening is invisible on light-weight default fonts.

use comrak::nodes::{AstNode, NodeValue};
use comrak::{Arena, parse_document};
use egui::{Color32, FontFamily, RichText, Ui};

/// Render `source` into `ui` as rich widgets.
pub fn render_markdown(ui: &mut Ui, source: &str, opts: &comrak::Options) {
    let arena = Arena::new();
    let tree = parse_document(&arena, source, opts);
    MarkdownRenderer.render_nodes(ui, tree);
}

struct MarkdownRenderer;

/// Styling state carried through the inline tree.
#[derive(Clone, Copy, Default)]
struct Style {
    bold: bool,
    italic: bool,
    strike: bool,
    size: Option<f32>,
}

impl Style {
    fn rt(&self, text: &str) -> RichText {
        let mut rt = RichText::new(text);
        if let Some(size) = self.size {
            rt = rt.size(size);
        }
        // Pick the closest real typeface for the active flags.
        let family = match (self.bold, self.italic) {
            (true, true) => Some(FontFamily::Name("BoldItalic".into())),
            (true, false) => Some(FontFamily::Name("Bold".into())),
            (false, true) => Some(FontFamily::Name("Italic".into())),
            (false, false) => None,
        };
        if let Some(f) = family {
            rt = rt.family(f);
        }
        if self.strike {
            rt = rt.strikethrough();
        }
        rt
    }
}

impl MarkdownRenderer {
    fn render_nodes<'a>(&self, ui: &mut Ui, node: &'a AstNode<'a>) {
        for child in node.children() {
            self.render_node(ui, child, Style::default());
        }
    }

    fn render_node<'a>(&self, ui: &mut Ui, node: &'a AstNode<'a>, _style: Style) {
        let data = node.data.borrow();
        match &data.value {
            NodeValue::Document => self.render_nodes(ui, node),

            NodeValue::Heading(h) => {
                let size = match h.level {
                    1 => 28.0,
                    2 => 23.0,
                    3 => 19.0,
                    4 => 16.5,
                    _ => 15.0,
                };
                ui.add_space(if h.level == 1 { 4.0 } else { 10.0 });
                // Headings are NOT pre-bolded: the heading's visual weight
                // comes from its larger size, and **bold** / *italic* markers
                // inside the heading text must visibly toggle the style so
                // users can tell whether their syntax works.
                let base = Style {
                    size: Some(size),
                    ..Default::default()
                };
                self.render_inline_flow(ui, node, base);
                if h.level <= 2 {
                    ui.add_space(2.0);
                    ui.separator();
                }
                ui.add_space(4.0);
            }

            NodeValue::Paragraph => {
                ui.add_space(4.0);
                self.render_inline_flow(ui, node, Style::default());
                ui.add_space(4.0);
            }

            NodeValue::CodeBlock(cb) => {
                ui.add_space(4.0);
                let meta = &cb.info;
                let code = &cb.literal;
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    if !meta.is_empty() {
                        ui.label(RichText::new(meta).small().color(Color32::GRAY));
                    }
                    // One label per line, Extend mode: preserves leading
                    // whitespace (indentation) exactly as typed.
                    for line in code.lines() {
                        ui.add(
                            egui::Label::new(RichText::new(line).monospace().size(13.0))
                                .wrap_mode(egui::TextWrapMode::Extend),
                        );
                    }
                });
                ui.add_space(4.0);
            }

            NodeValue::BlockQuote => {
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(3.0, ui.available_height()),
                        egui::Sense::hover(),
                    );
                    ui.painter().rect_filled(
                        rect,
                        1.0,
                        ui.visuals().widgets.noninteractive.bg_stroke.color,
                    );
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        self.render_nodes(ui, node);
                    });
                });
                ui.add_space(2.0);
            }

            NodeValue::List(list) => {
                ui.add_space(2.0);
                let ordered = list.list_type == comrak::nodes::ListType::Ordered;
                let start = list.start as u32;
                for (i, item) in node.children().enumerate() {
                    self.render_list_item(ui, item, ordered, start + i as u32);
                }
                ui.add_space(2.0);
            }

            NodeValue::Item(_) => {
                // Handled by render_list_item.
                self.render_nodes(ui, node);
            }

            NodeValue::ThematicBreak => {
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);
            }

            NodeValue::HtmlBlock(hb) => {
                ui.label(
                    RichText::new(format!(
                        "(HTML omitted in preview: {} bytes)",
                        hb.literal.len()
                    ))
                    .small()
                    .color(Color32::GRAY),
                );
            }

            // Inline-only nodes are handled by render_inline_flow.
            NodeValue::Text(_)
            | NodeValue::SoftBreak
            | NodeValue::LineBreak
            | NodeValue::Code(_)
            | NodeValue::HtmlInline(_)
            | NodeValue::Emph
            | NodeValue::Strong
            | NodeValue::Strikethrough
            | NodeValue::Link(_)
            | NodeValue::Image(_)
            | NodeValue::FootnoteReference(_)
            | NodeValue::FootnoteDefinition(_)
            | NodeValue::Superscript
            | NodeValue::Underline
            | NodeValue::SpoileredText
            | NodeValue::Math(_)
            | NodeValue::WikiLink(_)
            | NodeValue::Escaped
            | NodeValue::EscapedTag(_)
            | NodeValue::FrontMatter(_)
            | NodeValue::TaskItem(_)
            | NodeValue::Table(_)
            | NodeValue::TableRow(_)
            | NodeValue::TableCell
            | NodeValue::DescriptionList
            | NodeValue::DescriptionItem(_)
            | NodeValue::DescriptionTerm
            | NodeValue::DescriptionDetails
            | NodeValue::MultilineBlockQuote(_) => {}
        }
    }

    /// Render a list item, including task-list checkbox state.
    fn render_list_item<'a>(
        &self,
        ui: &mut Ui,
        item: &'a AstNode<'a>,
        ordered: bool,
        num: u32,
    ) {
        ui.horizontal_top(|ui| {
            let marker = if ordered {
                format!("{num}.")
            } else {
                "•".to_string()
            };
            ui.label(RichText::new(marker).monospace());

            // Task-list checkbox?
            let mut is_task = false;
            let mut checked = false;
            if let Some(first) = item.children().next() {
                if let NodeValue::Paragraph = first.data.borrow().value {
                    if let Some(text) = first.children().next() {
                        if let NodeValue::Text(ref t) = text.data.borrow().value {
                            let s = t.trim_start();
                            if s.starts_with("[ ] ") {
                                is_task = true;
                                checked = false;
                            } else if s.starts_with("[x] ") {
                                is_task = true;
                                checked = true;
                            }
                        }
                    }
                }
            }

            if is_task {
                let mut c = checked;
                ui.checkbox(&mut c, "");
            }

            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                for child in item.children() {
                    match child.data.borrow().value {
                        NodeValue::Paragraph => {
                            self.render_inline_flow(ui, child, Style::default());
                        }
                        _ => self.render_node(ui, child, Style::default()),
                    }
                }
            });
        });
    }

    // ---------------------------------------------------------------- inline

    /// Render a node's inline children as one flowing, wrapped line with a
    /// horizontal layout that has NO item spacing — so "A ", "fast", ", "
    /// sit tightly together like real text, with no gaps around styled runs.
    fn render_inline_flow<'a>(&self, ui: &mut Ui, node: &'a AstNode<'a>, style: Style) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            self.render_inline_children(ui, node, style);
        });
    }

    /// Recursively walk inline children, tracking bold/italic/strike flags
    /// so nested forms like ***text*** (Emph→Strong→Text) resolve to a real
    /// Bold-Italic typeface instead of literal asterisks.
    fn render_inline_children<'a>(
        &self,
        ui: &mut Ui,
        node: &'a AstNode<'a>,
        style: Style,
    ) {
        for child in node.children() {
            let data = child.data.borrow();
            match &data.value {
                NodeValue::Text(s) => {
                    ui.label(style.rt(s));
                }
                NodeValue::Strong => {
                    let mut next = style;
                    next.bold = true;
                    self.render_inline_children(ui, child, next);
                }
                NodeValue::Emph => {
                    let mut next = style;
                    next.italic = true;
                    self.render_inline_children(ui, child, next);
                }
                NodeValue::Strikethrough => {
                    let mut next = style;
                    next.strike = true;
                    self.render_inline_children(ui, child, next);
                }
                NodeValue::Code(c) => {
                    ui.label(
                        RichText::new(&c.literal)
                            .monospace()
                            .size(style.size.unwrap_or(14.0))
                            .background_color(Color32::from_gray(230)),
                    );
                }
                NodeValue::Link(_) => {
                    let label = collect_text(child);
                    let _ = ui.link(style.rt(&label));
                }
                NodeValue::Image(_) => {
                    let label = collect_text(child);
                    ui.label(
                        style
                            .rt(&format!("🖼️ {}", label))
                            .color(Color32::GRAY),
                    );
                }
                NodeValue::SoftBreak | NodeValue::LineBreak => {
                    ui.label(style.rt(" "));
                }
                _ => {
                    let label = collect_text(child);
                    if !label.is_empty() {
                        ui.label(style.rt(&label));
                    }
                }
            }
        }
    }
}

/// Recursively collect the plain text content of an AST node.
pub(crate) fn collect_text<'a>(node: &'a AstNode<'a>) -> String {
    let mut out = String::new();
    collect_text_into(node, &mut out);
    out
}

fn collect_text_into<'a>(node: &'a AstNode<'a>, out: &mut String) {
    let data = node.data.borrow();
    if let NodeValue::Text(ref s) = data.value {
        out.push_str(s);
    }
    for child in node.children() {
        collect_text_into(child, out);
    }
}
