//! Markdown -> standalone HTML export (comrak + embedded stylesheet).

use std::path::Path;

use comrak::markdown_to_html;

use super::{ExportResult, render_options};

const STYLE: &str = r#"
:root { color-scheme: light dark; }
body {
  font-family: -apple-system, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
  max-width: 48rem; margin: 2rem auto; padding: 0 1rem; line-height: 1.6;
  color: #1a1a1a; background: #ffffff;
}
@media (prefers-color-scheme: dark) {
  body { color: #e6e6e6; background: #17181c; }
  a { color: #7ab8ff; }
  code, pre { background: #23252b !important; }
  blockquote { color: #b0b0b0; border-left-color: #444 !important; }
  table td, table th { border-color: #444 !important; }
  hr { border-color: #444 !important; }
}
h1, h2, h3, h4, h5, h6 { line-height: 1.25; margin-top: 1.4rem; }
h1 { border-bottom: 1px solid #d0d0d0; padding-bottom: .3rem; }
h2 { border-bottom: 1px solid #e0e0e0; padding-bottom: .2rem; }
code, pre, kbd, samp {
  font-family: "Cascadia Code", Consolas, "Courier New", monospace;
  background: #f2f2f2; border-radius: 4px;
}
code { padding: .15em .35em; font-size: .9em; }
pre { padding: .8rem 1rem; overflow-x: auto; }
pre code { background: none; padding: 0; }
blockquote { margin: 1rem 0; padding: .2rem 1rem; color: #555; border-left: 4px solid #d0d0d0; }
table { border-collapse: collapse; margin: 1rem 0; width: 100%; }
th, td { border: 1px solid #d0d0d0; padding: .4rem .7rem; text-align: left; }
th { background: #f5f5f5; }
img { max-width: 100%; }
hr { border: none; border-top: 1px solid #d0d0d0; margin: 2rem 0; }
a { color: #0b62c9; text-decoration: none; }
a:hover { text-decoration: underline; }
ul.task-list { list-style-type: none; padding-left: 1.2rem; }
"#;

pub fn export(markdown: &str, path: &Path) -> ExportResult {
    let body = markdown_to_html(markdown, &render_options());
    let title = extract_title(markdown).unwrap_or_else(|| "RustMD Document".to_string());

    let html = format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{title}</title>\n<style>{STYLE}</style>\n</head>\n<body>\n{body}\n</body>\n</html>\n"
    );

    std::fs::write(path, html).map_err(|e| format!("Failed to write {}: {e}", path.display()))
}

/// Pull the first `# heading` from the document as the HTML <title>.
fn extract_title(markdown: &str) -> Option<String> {
    markdown.lines().find_map(|line| {
        let line = line.trim();
        line.strip_prefix("# ")
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_extraction() {
        assert_eq!(
            extract_title("# My Doc\n\ntext"),
            Some("My Doc".to_string())
        );
        assert_eq!(extract_title("no heading"), None);
    }

    #[test]
    fn exports_valid_html() {
        let dir = std::env::temp_dir();
        let path = dir.join("rustmd_test_export.html");
        export("# Hi\n\n**bold**", &path).unwrap();
        let s = std::fs::read_to_string(&path).unwrap();
        assert!(s.starts_with("<!DOCTYPE html>"));
        assert!(s.contains("<strong>bold</strong>"));
        assert!(s.contains("<title>Hi</title>"));
        std::fs::remove_file(&path).ok();
    }
}
