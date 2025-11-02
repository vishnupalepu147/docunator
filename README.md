# Docunator

<!-- Badges -->
[![CI](https://github.com/yourusername/docunator/actions/workflows/ci.yml/badge.svg)](https://github.com/yourusername/docunator/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/yourusername/docunator?display_name=tag)](https://github.com/yourusername/docunator/releases)
![Downloads](https://img.shields.io/github/downloads/yourusername/docunator/total)
![Rust](https://img.shields.io/badge/Rust-2024%20Edition-orange)
![Platforms](https://img.shields.io/badge/Platforms-macOS%20%7C%20Linux%20%7C%20Windows-informational)
[![License](https://img.shields.io/github/license/yourusername/docunator)](./LICENSE)

A cross-platform markdown documentation reader and editor designed specifically for developers. Docunator provides a clean, focused interface for viewing and editing project documentation without the clutter of traditional dual-pane markdown editors.

## Quick Links

- **Latest Releases**: https://github.com/yourusername/docunator/releases
- **CI Runs**: https://github.com/yourusername/docunator/actions
- **Documentation**: [Docs/](./Docs/)

## The Problem

Existing markdown viewers and editors typically use a dual-pane view (edit on left, preview on right) which:
- Takes up unnecessary screen space
- Creates visual clutter
- Makes it hard to focus on the content
- Doesn't integrate well with IDE workflows

Additionally, finding and navigating documentation across a project can be cumbersome.

## The Solution

Docunator provides:
- **Single-pane rendering**: Always view your markdown in beautiful rendered form
- **Inline editing**: Double-click or middle-click to edit exactly where you need to
- **Project-wide navigation**: Tree view of all markdown files in your project
- **Powerful search**: Real-time search across all documentation with regex support
- **Tab management**: Keep multiple docs open with README.md always pinned
- **File watching**: Auto-reload when files change externally

Think of it as a secondary window next to your IDE, dedicated to documentation.

## Features

### 🎨 Rendering & Editing
- **GitHub Flavored Markdown** support (tables, task lists, strikethrough, etc.)
- **Render-first view**: Always see your documentation as it's meant to be seen
- **Inline editing**: Double-click to edit, ESC to save, Ctrl+ESC to cancel
- **Syntax highlighting**: Color-coded markdown in edit mode
- **Auto-save**: Changes are saved when you exit edit mode

### 📁 File Management
- **Recursive scanning**: Automatically finds all markdown files in your project
- **Tree view**: Organized display of your documentation structure
- **CRUD operations**: Create, rename, and delete files directly from the UI
- **README.md pinning**: Root README always accessible in the first tab
- **File watching**: Auto-refresh when files change on disk

### 🔍 Search
- **Real-time search**: Find content across all markdown files instantly
- **Regex support**: Powerful pattern matching for advanced queries
- **Jump to location**: Click search results to open file at exact line
- **Context preview**: See matching lines in search results

### 🪟 UI/UX
- **Tab management**: Multiple files open simultaneously
- **Pinned tabs**: README.md stays accessible
- **Dark theme**: Easy on the eyes for long documentation sessions
- **Responsive layout**: Adapts to your window size
- **Cross-platform**: Native performance on Windows, macOS, and Linux

## Screenshots

*Coming soon*

## Installation

### Download Pre-built Binaries

Download the latest release for your platform from the [Releases page](https://github.com/yourusername/docunator/releases):

- **Windows**: `docunator-windows-x86_64.exe`
- **macOS**: `docunator-macos-universal` (Intel + Apple Silicon)
- **Linux**: `docunator-linux-x86_64`

### Build from Source

#### Prerequisites

- Rust 2024 Edition (stable channel)
- Git

#### Steps

```bash
# Clone the repository
git clone https://github.com/yourusername/docunator.git
cd docunator

# Build the project
cargo build --release

# Run the application
cargo run --release
```

The compiled binary will be available at `target/release/docunator` (or `docunator.exe` on Windows).

## Usage

### Opening a Project

1. Launch Docunator
2. Click "Open Folder" in the left sidebar
3. Select your project directory containing markdown files
4. If a `README.md` exists in the root, it will open automatically

### Viewing Documentation

- Click any file in the tree view to open it
- Files open in tabs at the top of the window
- The root `README.md` is always pinned to the first tab

### Editing Documentation

1. **Enter edit mode**: Double-click or middle-click anywhere in the rendered view
2. **Edit**: The cursor will be placed at your click location with the raw markdown
3. **Save**: Press `ESC` to save changes and return to render mode
4. **Cancel**: Press `Ctrl+ESC` (or `Cmd+ESC` on macOS) to discard changes

### Searching

1. Type in the search box in the left sidebar
2. Results appear in real-time in the right sidebar
3. Click any result to jump to that file and line
4. Use regex patterns for advanced searching (e.g., `\w+@\w+\.\w+` for emails)

### File Operations

- **Create**: Click "+ New File" button or right-click in tree view
- **Rename**: Right-click a file and select "Rename"
- **Delete**: Right-click a file and select "Delete"

## Configuration

Docunator looks for a configuration file at:
- **Windows**: `%APPDATA%\docunator\config.toml`
- **macOS**: `~/Library/Application Support/docunator/config.toml`
- **Linux**: `~/.config/docunator/config.toml`

Example configuration:

```toml
[ui]
theme = "dark"
font_size = 14
tab_size = 4

[editor]
auto_save = true
show_line_numbers = true
wrap_text = true

[search]
case_sensitive = false
regex_enabled = true
max_results = 100
```

## Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Ctrl+O` / `Cmd+O` | Open folder |
| `Ctrl+F` / `Cmd+F` | Focus search |
| `Ctrl+N` / `Cmd+N` | New file |
| `Ctrl+W` / `Cmd+W` | Close current tab |
| `Ctrl+Tab` | Next tab |
| `Ctrl+Shift+Tab` | Previous tab |
| `ESC` | Save and exit edit mode |
| `Ctrl+ESC` / `Cmd+ESC` | Cancel edit mode |
| `Double-click` | Enter edit mode |
| `Middle-click` | Enter edit mode |

## Development

### Project Structure

```
docunator/
├── src/
│   ├── main.rs          # Application entry point
│   ├── app.rs           # Main application logic
│   ├── error.rs         # Error types
│   ├── markdown.rs      # Markdown rendering
│   ├── scanner.rs       # File system scanning
│   ├── search.rs        # Search engine
│   └── ui.rs            # UI state management
├── ui/
│   └── main.slint       # Slint UI definition
├── Docs/                # Project documentation
│   └── CodingGuidelines.md
├── Cargo.toml           # Rust dependencies
├── clippy.toml          # Linter configuration
└── README.md            # This file
```

### Building

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Run tests
cargo test

# Run with logging
RUST_LOG=debug cargo run
```

### Code Quality

```bash
# Format code
cargo fmt

# Run linter
cargo clippy -- -D warnings -D clippy::pedantic

# Run all checks
cargo fmt && cargo clippy -- -D warnings && cargo test
```

### Running Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_scanner_finds_markdown_files
```

## Contributing

We welcome contributions! Please see [Docs/CodingGuidelines.md](./Docs/CodingGuidelines.md) for detailed guidelines.

### Quick Start for Contributors

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes following the coding guidelines
4. Run tests and linting (`cargo test && cargo clippy`)
5. Commit your changes (`git commit -m 'Add amazing feature'`)
6. Push to your branch (`git push origin feature/amazing-feature`)
7. Open a Pull Request

### Code of Conduct

- Be respectful and inclusive
- Provide constructive feedback
- Focus on the code, not the person
- Help others learn and grow

## Documentation

- **[Getting Started](./Docs/GettingStarted.md)** - Setup and development guide
- **[Coding Guidelines](./Docs/CodingGuidelines.md)** - Rust coding standards and best practices
- **[Contributing](./Docs/Contributing.md)** - Detailed contribution guide
- **[Architecture](./Docs/Architecture.md)** - System design and component overview *(coming soon)*

## Roadmap

- [ ] v0.1.0 - Initial release with core features
- [ ] v0.2.0 - Git integration (show modified files, commit from UI)
- [ ] v0.3.0 - Plugin system for custom renderers
- [ ] v0.4.0 - Collaborative editing support
- [ ] v0.5.0 - Export to PDF/HTML
- [ ] v1.0.0 - Stable release

## Technology Stack

- **Language**: Rust (2024 Edition)
- **UI Framework**: [Slint](https://slint.dev/)
- **Markdown**: [pulldown-cmark](https://github.com/raphlinus/pulldown-cmark)
- **Syntax Highlighting**: [syntect](https://github.com/trishume/syntect)
- **File Watching**: [notify](https://github.com/notify-rs/notify)
- **Search**: [regex](https://github.com/rust-lang/regex)

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- Inspired by the need for better developer documentation tools
- Built with the amazing Rust ecosystem
- UI powered by Slint framework

## Support

- **Issues**: [GitHub Issues](https://github.com/yourusername/docunator/issues)
- **Discussions**: [GitHub Discussions](https://github.com/yourusername/docunator/discussions)
- **Email**: your.email@example.com

---

Made with ❤️ by developers, for developers.
