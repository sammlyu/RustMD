# Project Specification: Portable Rust WYSIWYG Markdown Editor & Viewer

## 1. Objective
Build a fast, lightweight, and fully portable desktop **WYSIWYG Markdown Editor and Viewer** written entirely in **Rust**. The application must compile into standalone native Windows executables that can run on any Windows PC without installation or external runtime dependencies.

## 2. Hard Constraints & Requirements
- **Language:** 100% Rust (compiled binary; **NOT** a PowerShell script, batch file, or interpreted wrapper).
- **No Heavy Frameworks:** Strictly **NO Electron**, Tauri (if requiring heavy WebView2 bundling for portability), Chromium, CEF, or Node.js.
- **UI Framework:** Use a pure native Rust GPU/CPU GUI framework such as `egui`/`eframe`, `iced`, or `slint` to ensure instant startup, minimal RAM usage, and a tiny binary footprint.
- **Portability:** Must run as a standalone `.exe` (no installer required, no registry edits; save any optional config/settings as a local `.toml` or `.json` file next to the executable).
- **Target Architectures (Windows):** Provide build instructions, `.cargo/config.toml`, and/or a build script/GitHub Actions workflow to compile for:
  - `i686-pc-windows-msvc` (Windows x86 / 32-bit)
  - `x86_64-pc-windows-msvc` (Windows x64 / 64-bit)
  - `aarch64-pc-windows-msvc` (Windows ARM64)
- **Size & Speed Optimization:** Include a release profile in `Cargo.toml` optimized for small binary size and high runtime performance (e.g., `opt-level = "z"` or `"s"`, `lto = true`, `codegen-units = 1`, `strip = true`).

## 3. Core Features
1. **Dual & Split View Modes:**
   - **Code Mode:** Clean Markdown source editor with syntax highlighting, line numbers, and monospace font.
   - **Typeset (Preview) Mode:** High-quality rendered Markdown view supporting CommonMark + GFM (headings, bold/italic, strikethrough, tables, task lists, blockquotes, code blocks, links, and local images).
   - **WYSIWYG / Split Mode:** Either a live synchronized split-pane (Code + Typeset side-by-side) or direct inline rich-text editing where formatting updates visually in real time.
2. **Formatting Toolbar & Shortcuts:**
   - Quick-insert buttons and keyboard shortcuts (`Ctrl+B`, `Ctrl+I`, `Ctrl+K`, headings, lists, code blocks, tables).
3. **File Operations:**
   - Create New, Open (`.md`, `.markdown`, `.txt`), Save, Save As, and Drag-and-Drop file opening.
   - Unsaved changes indicator and prompt before closing/overwriting.
   - Optional Light/Dark theme toggle.
4. **Native Export / Conversion Engine (Pure Rust, no external CLI tools required):**
   - **Export to HTML:** Convert Markdown to a clean, self-contained `.html` file with embedded CSS styling (using `pulldown-cmark` or `comrak`).
   - **Export to PDF:** Generate a properly formatted `.pdf` file directly from the parsed Markdown AST using pure Rust crates (e.g., `printpdf` or `genpdf`).
   - **Export to Word (`.docx`):** Generate a valid Microsoft Word `.docx` document directly in Rust (e.g., using `docx-rs`).

## 4. Suggested Architecture & Crates
- **GUI & App Shell:** `eframe` / `egui` (with `egui_commonmark` or custom `pulldown-cmark` renderer for typeset mode).
- **Markdown Parsing:** `pulldown-cmark` (fast, zero-copy CommonMark + GFM parser) or `comrak`.
- **Native File Dialogs:** `rfd` (Rusty File Dialogs, lightweight native Windows dialogs).
- **Exporting:**
  - HTML: Built-in `pulldown-cmark::html` + embedded minimal stylesheet.
  - PDF: `printpdf` or `genpdf` (embed a lightweight font or support Windows system fonts cleanly).
  - DOCX: `docx-rs` (mapping Markdown AST nodes—headings, paragraphs, bold/italic runs, lists, code blocks, tables—to Word elements).

## 5. Expected Deliverables
Please generate the complete, ready-to-compile Rust project:
1. **`Cargo.toml`** — All dependencies and size-optimized `[profile.release]` settings.
2. **`src/main.rs` (and modular files under `src/`)** — Clean, well-structured, fully implemented code with no placeholders or `TODO`s:
   - `src/app.rs` (UI state, toolbar, Code/Typeset/Split view modes, file handling).
   - `src/export/html.rs` (Markdown -> standalone HTML converter).
   - `src/export/pdf.rs` (Markdown -> PDF converter).
   - `src/export/docx.rs` (Markdown -> DOCX converter).
3. **Build & Portability Guide (`README.md`)** — Exact `rustup target add` and `cargo build --release --target ...` commands to produce the portable `x86`, `x64`, and `ARM64` Windows executables.

## 6. Acceptance Criteria
- Compiles cleanly with `cargo build --release` on Windows without warnings or missing dependencies.
- Produces a single small, portable `.exe` per architecture (x86, x64, ARM64).
- Opens, edits, views (in both Code and Typeset modes), and saves Markdown files smoothly.
- Exports valid, readable `.html`, `.pdf`, and `.docx` files directly from within the app with zero external tools installed.