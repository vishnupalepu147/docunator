[← Back to README](../README.md)

# Getting Started with Docunator

- **ID:** `GETTING-STARTED-001`
- **Status:** `Active`
- **Version:** `1.0.0`

This guide will help you get started with developing and contributing to Docunator.

## Prerequisites

Before you begin, ensure you have the following installed:

- **Rust** (stable channel, 2024 edition)
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
  
- **Git**
  ```bash
  # Windows (using winget)
  winget install Git.Git
  
  # macOS (using Homebrew)
  brew install git
  
  # Linux (Debian/Ubuntu)
  sudo apt-get install git
  ```

## Quick Start

### 1. Clone the Repository

```bash
git clone https://github.com/yourusername/docunator.git
cd docunator
```

### 2. Build the Project

```bash
# Debug build (faster compilation, slower runtime)
cargo build

# Release build (slower compilation, optimized runtime)
cargo build --release
```

### 3. Run Tests

```bash
cargo test
```

### 4. Run the Application

```bash
# Debug mode
cargo run

# Release mode
cargo run --release
```

## Project Structure

```
docunator/
├── .github/
│   ├── workflows/          # CI/CD pipelines
│   │   ├── ci.yml         # Continuous integration
│   │   └── release.yml    # Release automation
│   └── ISSUE_TEMPLATE/    # GitHub issue templates
├── Docs/                   # Project documentation
│   ├── CodingGuidelines.md
│   ├── Contributing.md
│   └── GettingStarted.md  # This file
├── src/                    # Rust source code
│   ├── main.rs            # Application entry point
│   ├── app.rs             # Main application logic
│   ├── error.rs           # Error types
│   ├── markdown.rs        # Markdown rendering
│   ├── scanner.rs         # File system scanning
│   ├── search.rs          # Search engine
│   └── ui.rs              # UI state management
├── ui/                     # Slint UI definitions
│   └── main.slint         # Main UI layout
├── Cargo.toml             # Rust dependencies
├── clippy.toml            # Linter configuration
├── build.rs               # Build script
└── README.md              # Project overview
```

## Development Workflow

### 1. Create a Feature Branch

```bash
git checkout -b feature/your-feature-name
```

### 2. Make Your Changes

Follow the [Coding Guidelines](./CodingGuidelines.md) when making changes.

### 3. Run Quality Checks

```bash
# Format code
cargo fmt

# Run linter
cargo clippy -- -D warnings -D clippy::pedantic

# Run tests
cargo test

# All checks at once
cargo fmt && cargo clippy -- -D warnings && cargo test
```

### 4. Commit Your Changes

```bash
git add .
git commit -m "feat: add your feature description"
```

Follow [Conventional Commits](https://www.conventionalcommits.org/) format.

### 5. Push and Create PR

```bash
git push origin feature/your-feature-name
```

Then create a Pull Request on GitHub.

## Common Development Tasks

### Adding a New Dependency

1. Add to `Cargo.toml`:
   ```toml
   [dependencies]
   new-crate = "1.0"
   ```

2. Run `cargo build` to download and compile

3. Import in your code:
   ```rust
   use new_crate::SomeType;
   ```

### Running with Logging

```bash
# Info level
RUST_LOG=info cargo run

# Debug level
RUST_LOG=debug cargo run

# Trace level (very verbose)
RUST_LOG=trace cargo run
```

### Building for Different Platforms

```bash
# Current platform
cargo build --release

# Windows (from Linux/macOS)
cargo build --release --target x86_64-pc-windows-gnu

# macOS (from Linux/Windows)
cargo build --release --target x86_64-apple-darwin

# Linux (from Windows/macOS)
cargo build --release --target x86_64-unknown-linux-gnu
```

### Running Specific Tests

```bash
# Run all tests
cargo test

# Run tests in a specific module
cargo test scanner::tests

# Run a specific test
cargo test test_scanner_finds_markdown_files

# Run tests with output
cargo test -- --nocapture
```

## Troubleshooting

### Build Errors

**Problem**: Slint compilation errors

**Solution**: Ensure you have the latest Slint version:
```bash
cargo update -p slint
```

**Problem**: Missing system dependencies (Linux)

**Solution**: Install required packages:
```bash
sudo apt-get update
sudo apt-get install -y libxcb-render0-dev libxcb-shape0-dev \
  libxcb-xfixes0-dev libxkbcommon-dev libssl-dev libfontconfig1-dev
```

### Test Failures

**Problem**: Tests fail with file permission errors

**Solution**: Ensure test directories are writable:
```bash
chmod -R 755 target/
```

**Problem**: Tests timeout

**Solution**: Increase timeout:
```bash
cargo test -- --test-threads=1
```

### Runtime Issues

**Problem**: Application crashes on startup

**Solution**: Run with debug logging:
```bash
RUST_LOG=debug cargo run
```

**Problem**: UI doesn't render correctly

**Solution**: Check Slint version compatibility:
```bash
cargo tree | grep slint
```

## IDE Setup

### Visual Studio Code

Recommended extensions:
- **rust-analyzer**: Rust language server
- **CodeLLDB**: Debugging support
- **Even Better TOML**: TOML syntax highlighting
- **Slint**: Slint UI language support

### IntelliJ IDEA / CLion

Install plugins:
- **Rust**: Official Rust plugin
- **TOML**: TOML support

## Next Steps

- Read the [Coding Guidelines](./CodingGuidelines.md)
- Review the [Contributing Guide](./Contributing.md)
- Check out [open issues](https://github.com/yourusername/docunator/issues)
- Join discussions on [GitHub Discussions](https://github.com/yourusername/docunator/discussions)

## Getting Help

- **Documentation**: Check the `Docs/` directory
- **Issues**: [GitHub Issues](https://github.com/yourusername/docunator/issues)
- **Discussions**: [GitHub Discussions](https://github.com/yourusername/docunator/discussions)
- **Email**: your.email@example.com

[← Back to README](../README.md)
