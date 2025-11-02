//! Main application module
//!
//! This module contains the core `App` struct which manages the application lifecycle,
//! coordinates between different subsystems (search, rendering, file watching), and
//! sets up the UI event loop.

use crate::error::{DocunatorError, Result};
use crate::markdown::MarkdownRenderer;
use crate::scanner::Scanner;
use crate::search::SearchEngine;
use crate::ui_callbacks::CallbackState;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use slint::ComponentHandle;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Main application coordinator
///
/// The `App` struct is the entry point for the application. It manages:
/// - Search engine for full-text search across markdown files
/// - Markdown renderer for converting markdown to HTML
/// - File system watcher for detecting changes
///
/// UI state and file management are handled by separate modules to reduce complexity.
pub struct App {
    state: Arc<Mutex<AppState>>,
}

/// Internal application state
///
/// This struct contains the core subsystems that need to be shared across
/// the application but are not directly related to UI callbacks.
struct AppState {
    search_engine: SearchEngine,
    markdown_renderer: MarkdownRenderer,
    _watcher: Option<RecommendedWatcher>,
}

impl App {
    /// Create a new application instance
    ///
    /// # Errors
    ///
    /// Currently always succeeds, but returns a `Result` for future extensibility
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use docunator::app::App;
    ///
    /// let app = App::new().expect("Failed to create app");
    /// app.run().expect("Failed to run app");
    /// ```
    pub fn new() -> Result<Self> {
        let state = AppState {
            search_engine: SearchEngine::new(Vec::new()),
            markdown_renderer: MarkdownRenderer::new(),
            _watcher: None,
        };

        Ok(Self {
            state: Arc::new(Mutex::new(state)),
        })
    }

    /// Open a project folder
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the project folder to open
    ///
    /// # Errors
    ///
    /// Returns an error if the folder cannot be scanned or the file watcher cannot be set up
    #[allow(dead_code)]
    pub fn open_folder(&self, path: PathBuf) -> Result<()> {
        let mut state = self
            .state
            .lock()
            .map_err(|e| DocunatorError::UiError(format!("Lock error: {}", e)))?;

        // Create scanner and scan for markdown files
        let scanner = Scanner::new(path.clone())?;
        let files = scanner.scan()?;

        tracing::info!("Found {} markdown files in {:?}", files.len(), path);

        // Update search engine
        state.search_engine.update_files(files.clone());

        // Set up file watcher
        let state_clone = Arc::clone(&self.state);
        let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            if let Ok(_event) = res {
                if let Ok(_state) = state_clone.lock() {
                    // File system changed - could trigger rescan here
                    tracing::debug!("File system changed");
                }
            }
        })?;

        watcher.watch(&path, RecursiveMode::Recursive)?;
        state._watcher = Some(watcher);

        Ok(())
    }

    /// Run the application
    ///
    /// # Errors
    ///
    /// Returns an error if the UI cannot be created or if there's an error during execution
    pub fn run(&self) -> Result<()> {
        tracing::info!("Initializing UI...");

        // Create the Slint UI
        let ui = crate::MainWindow::new()
            .map_err(|e| DocunatorError::UiError(format!("Failed to create UI: {}", e)))?;

        tracing::info!("UI created successfully");

        // Set up initial state
        ui.set_current_content("# Welcome to Docunator\n\nClick 'Open Project' to get started.".into());
        ui.set_is_editing(false);

        // Create callback state
        let callback_state = Arc::new(Mutex::new(CallbackState::new()));

        // Set up UI callbacks
        self.setup_callbacks(&ui, &callback_state);

        tracing::info!("Starting UI event loop...");

        // Run the UI
        ui.run()
            .map_err(|e| DocunatorError::UiError(format!("UI error: {}", e)))?;

        tracing::info!("Application shutting down");
        Ok(())
    }

    /// Set up all UI callbacks
    fn setup_callbacks(&self, ui: &crate::MainWindow, state: &Arc<Mutex<CallbackState>>) {
        // Open folder callback
        let ui_weak = ui.as_weak();
        let state_clone = Arc::clone(state);
        ui.on_open_folder(move || {
            crate::ui_callbacks::handle_open_folder(&ui_weak, &state_clone);
        });

        // Directory toggle callback
        let ui_weak = ui.as_weak();
        let state_clone = Arc::clone(state);
        ui.on_directory_toggled(move |index| {
            crate::ui_callbacks::handle_directory_toggle(&ui_weak, &state_clone, index);
        });

        // File selected callback
        let ui_weak = ui.as_weak();
        let state_clone = Arc::clone(state);
        ui.on_file_selected(move |path| {
            crate::ui_callbacks::handle_file_selected(&ui_weak, &state_clone, path);
        });

        // Tab selected callback
        let ui_weak = ui.as_weak();
        let state_clone = Arc::clone(state);
        ui.on_tab_selected(move |index| {
            crate::ui_callbacks::handle_tab_selected(&ui_weak, &state_clone, index);
        });

        // Tab closed callback
        let ui_weak = ui.as_weak();
        let state_clone = Arc::clone(state);
        ui.on_tab_closed(move |index| {
            crate::ui_callbacks::handle_tab_closed(&ui_weak, &state_clone, index);
        });

        // Search callback
        ui.on_search_triggered(move |query| {
            tracing::info!("Search triggered: {}", query);
            // TODO: Implement search functionality
        });

        // Edit mode callbacks
        ui.on_edit_mode_entered(move |x, y| {
            tracing::info!("Edit mode entered at ({}, {})", x, y);
            // TODO: Implement edit mode
        });

        ui.on_edit_mode_save(move || {
            tracing::info!("Edit mode save");
            // TODO: Implement save functionality
        });

        ui.on_edit_mode_cancel(move || {
            tracing::info!("Edit mode cancel");
            // TODO: Implement cancel functionality
        });

        // File operations callbacks
        ui.on_create_file(move |parent| {
            tracing::info!("Create file in: {}", parent);
            // TODO: Implement file creation
        });

        ui.on_delete_file(move |path| {
            tracing::info!("Delete file: {}", path);
            // TODO: Implement file deletion
        });

        ui.on_rename_file(move |old_path, new_name| {
            tracing::info!("Rename file: {} -> {}", old_path, new_name);
            // TODO: Implement file renaming
        });

        ui.on_search_result_clicked(move |path, line| {
            tracing::info!("Search result clicked: {} line {}", path, line);
            // TODO: Implement search result navigation
        });
    }

    /// Render a markdown file to HTML
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the markdown file to render
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read or rendered
    #[allow(dead_code)]
    pub fn render_file(&self, path: &PathBuf) -> Result<String> {
        let state = self
            .state
            .lock()
            .map_err(|e| DocunatorError::UiError(format!("Lock error: {}", e)))?;
        state.markdown_renderer.render_file(path)
    }

    /// Search across all indexed files
    ///
    /// # Arguments
    ///
    /// * `query` - Search query string
    /// * `use_regex` - Whether to treat the query as a regular expression
    ///
    /// # Errors
    ///
    /// Returns an error if the search fails or if the regex is invalid
    #[allow(dead_code)]
    pub fn search(&self, query: &str, use_regex: bool) -> Result<Vec<crate::search::SearchResult>> {
        let state = self
            .state
            .lock()
            .map_err(|e| DocunatorError::UiError(format!("Lock error: {}", e)))?;
        state.search_engine.search(query, use_regex)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_app_creation() -> anyhow::Result<()> {
        let app = App::new()?;
        // App should be created successfully
        assert!(app.state.lock().is_ok());
        Ok(())
    }

    #[test]
    fn test_app_open_folder() -> anyhow::Result<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        fs::write(root.join("README.md"), "# Test")?;
        fs::write(root.join("doc.md"), "# Doc")?;

        let app = App::new()?;
        app.open_folder(root.to_path_buf())?;

        // Verify the folder was opened successfully
        let state = app.state.lock().unwrap();
        assert!(state._watcher.is_some());

        Ok(())
    }
}
