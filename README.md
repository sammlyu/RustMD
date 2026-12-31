# RustMD — Portable WYSIWYG Markdown Editor & Viewer

A **fast**, **lightweight**, and **fully portable** desktop Markdown editor and viewer written entirely in **Rust**. Compiles into standalone native Windows executables that run on any Windows PC without installation or external runtime dependencies.

## ✨ Features

### Core (Milestone 1 — Complete)
- **Dual & Split View Modes:**
  - **Code Mode:** Clean Markdown source editor with monospace font
  - **Preview Mode:** High-quality rendered Markdown view (CommonMark + GFM)
  - **Split Mode:** Synchronized split-pane (Code + Preview side-by-side)
- **Formatting Toolbar & Shortcuts:**
  - Quick-insert buttons: Bold (`Ctrl+B`), Italic (`Ctrl+I`), Link (`Ctrl+K`), Strikethrough, Code blocks, Task lists
  - File operations: New (`Ctrl+N`), Open (`Ctrl+O`), Save (`Ctrl+S`), Save As
- **File Operations:**
  - Open (`.md`, `.markdown`, `.txt`), Save, Save As
  - Unsaved changes indicator and prompt before closing/overwriting
  - Light/Dark theme toggle (persisted to local config)
- **Portable:**
  - Standalone `.exe` (no installer, no registry edits)
  - Settings saved as `rustmd.toml` next to the executable

### Export Engines (Milestone 3 — Complete)
- **Export to HTML:** Convert Markdown to a clean, self-contained `.html` file with embedded CSS styling (responsive, dark-mode aware)
- **Export to PDF:** Generate a properly formatted `.pdf` file directly from the parsed Markdown AST using `printpdf` (pure Rust, no external tools)
- **Export to Word (`.docx`):** Generate a valid Microsoft Word `.docx` document using `docx-rs` (pure Rust, valid OOXML)

## 🚀 Build Instructions

### Prerequisites
1. **Rust toolchain** (1.75 or later):
   ```powershell
   winget install Rustlang.Rustup
   rustup default stable-msvc
   ```

2. **MSVC Build Tools** (for linking on Windows):
   ```powershell
   winget install Microsoft.VisualStudio.2022.BuildTools
   # In the installer, select "Universal Windows Platform development" and ".NET desktop development"
   # Or use the command line:
   # vs_buildtools.exe --quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended
   ```

### Build for Current Architecture (x64)
```powershell
cargo build --release
```

The optimized binary will be at `target\release\rustmd.exe`.

### Build for All Target Architectures

#### Windows x86 (32-bit)
```powershell
rustup target add i686-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc
```

#### Windows x64 (64-bit) — default on x64 hosts
```powershell
cargo build --release
```

#### Windows ARM64
```powershell
rustup target add aarch64-pc-windows-msvc
cargo build --release --target aarch64-pc-windows-msvc
```

> **⚠️ ARM64 note:** The ARM64 build requires the MSVC **ARM64 cross-compilation
> libraries** (`lib\arm64\msvcrt.lib` etc.), which are *not* included in a default
> "Visual C++ Build Tools" install. Two ways to get them:
>
> 1. **Full Visual Studio 2022** — during install, add the individual components
>    *"MSVC v143 - VS 2022 C++ ARM64/ARM64EC End Support"* and the ARM64 debugging runtime.
> 2. **GitHub Actions (recommended)** — the included workflow
>    (`.github/workflows/build.yml`) builds all three architectures automatically,
>    using Microsoft's native `windows-2022-arm64` runner for ARM64. Push a `v*` tag
>    and the release workflow attaches `rustmd-windows.zip` (x64 + x86 + ARM64) to a GitHub Release.

### Build Script (All Architectures)
```powershell
# build-all.ps1
rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
cargo build --release --target aarch64-pc-windows-msvc  # requires ARM64 MSVC libs

Write-Host "Build complete! Binaries in target\<arch>\release\"
```

## 📦 Portability

RustMD produces **single-file executables** with **zero external dependencies**:

- **No installer required** — just copy the `.exe` and run
- **No registry edits** — all settings stored in `rustmd.toml` next to the executable
- **No runtime dependencies** — no Visual C++ Redistributable, no .NET, no Java
- **Tiny footprint** — optimized with `opt-level = "z"`, LTO, and strip symbols

### Prebuilt Binaries (CI)

All three Windows architectures are built automatically by GitHub Actions on every
push and tag:

| Architecture | Target | Runner |
|---|---|---|
| x64 | `x86_64-pc-windows-msvc` | `windows-latest` |
| x86 (32-bit) | `i686-pc-windows-msvc` | `windows-latest` (cross) |
| ARM64 | `aarch64-pc-windows-msvc` | `windows-2022-arm64` (native) |

To trigger a release: `git tag v0.1.0 && git push --tags` — the workflow attaches
`rustmd-windows.zip` containing all three binaries.

### Recommended Distribution
1. Build release binaries for your target architectures
2. Zip each binary separately (or bundle all three in one archive)
3. Include a copy of this README for end users

## 🛠️ Development

### Project Structure
```
D:\RustMD\
├── Cargo.toml              # Dependencies + size-optimized release profile
├── .cargo\config.toml      # Target architecture notes
├── README.md               # This file
├── src\
│   ├── main.rs             # eframe entry point
│   ├── lib.rs              # Library surface (app + exports)
│   ├── app.rs              # UI state, toolbar, view modes, file handling
│   ├── preview.rs          # comrak AST → egui widget renderer
│   └── export\
│       ├── mod.rs          # Export dispatcher
│       ├── html.rs         # Markdown → HTML (comrak + embedded CSS)
│       ├── pdf.rs          # Markdown → PDF (printpdf)
│       └── docx.rs         # Markdown → DOCX (docx-rs)
└── target\                 # Build artifacts (gitignored)
```

### Key Dependencies
| Crate | Purpose | Version |
|-------|---------|---------|
| `eframe` / `egui` | Pure-Rust GPU-accelerated GUI | 0.29 |
| `comrak` | CommonMark + GFM parser (tables, task lists, strikethrough) | 0.29 |
| `rfd` | Native file dialogs (Open/Save) | 0.15 |
| `printpdf` | PDF generation (pure Rust) | 0.7 |
| `docx-rs` | DOCX generation (pure Rust, valid OOXML) | 0.4 |
| `serde` + `toml` | Settings persistence | 1 / 0.8 |

### Release Profile Optimization
```toml
[profile.release]
opt-level = "z"       # optimize for size
lto = true            # link-time optimization
codegen-units = 1     # single codegen unit for better inlining
strip = true          # strip symbols
panic = "abort"       # smaller binary; GUI apps shouldn't unwind anyway
```

### Running Tests
```powershell
cargo test
```

Expected output:
```
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured
```

## 🎨 Usage

### Keyboard Shortcuts
- **Ctrl+N** — New document
- **Ctrl+O** — Open file
- **Ctrl+S** — Save (or Save As if untitled)
- **Ctrl+B** — Bold (wraps selection in `**`)
- **Ctrl+I** — Italic (wraps selection in `*`)
- **Ctrl+K** — Link (inserts `[](url)`)

### Toolbar Buttons
- 📄 New / 📂 Open / 💾 Save / Save As…
- **Code** / **Preview** / **Split** — View mode toggle
- 🌙 Dark — Theme toggle (light/dark)
- **B** / **I** / **<S>** / 🔗 / ` ``` ` / ☑ — Formatting shortcuts

### Export
Currently, export is available via the library API. To export from code:
```rust
use rustmd::export;
use std::path::Path;

let markdown = "# Hello\n\n**World**";
export::export(markdown, Path::new("output.html"))?;  // or .pdf, .docx
```

**Note:** UI integration for export (Export menu/button) is planned for Milestone 4.

## 🐛 Troubleshooting

### "linker `link.exe` not found"
Install MSVC Build Tools (see Prerequisites above).

### "cannot find module or crate `X`"
Run `cargo clean` and rebuild. If the issue persists, check that all dependencies are listed in `Cargo.toml`.

### Binary is larger than expected
Ensure you're building with `--release` (not `--debug`). The release profile uses `opt-level = "z"` and LTO to minimize size.

## 📄 License

MIT License — see `LICENSE` file for details.

## 🙏 Acknowledgments

- [egui](https://github.com/emilk/egui) — Pure-Rust immediate mode GUI
- [comrak](https://github.com/kivikakk/comrak) — CommonMark + GFM parser
- [printpdf](https://github.com/JFrogDev/printpdf) — PDF generation
- [docx-rs](https://github.com/SorensenCo/docx-rs) — DOCX generation

---

**Built with ❤️ in Rust** — No Electron, no Chromium, no Node.js. Just pure, portable Rust.
