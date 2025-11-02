//! UI callback handlers for the main application window
//!
//! This module contains all the callback functions that handle UI events
//! such as file selection, tab management, and directory toggling.

use crate::file_manager::FileManager;
use crate::scanner::Scanner;
use crate::tree_builder::TreeBuilder;
use slint::Model;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Shared state for UI callbacks
pub(crate) struct CallbackState {
    pub scanner: Option<Scanner>,
    pub files: Vec<crate::scanner::MarkdownFile>,
    pub file_manager: FileManager,
    pub tree_builder: TreeBuilder,
}

impl CallbackState {
    pub fn new() -> Self {
        Self {
            scanner: None,
            files: Vec::new(),
            file_manager: FileManager::new(),
            tree_builder: TreeBuilder::new(),
        }
    }
}

/// Handle the "open folder" callback
///
/// Opens a native folder picker dialog and scans the selected folder for markdown files.
pub fn handle_open_folder(
    ui_weak: &slint::Weak<crate::MainWindow>,
    state: &Arc<Mutex<CallbackState>>,
) {
    tracing::info!("Open project dialog triggered");

    // Show native folder picker dialog
    let folder = rfd::FileDialog::new()
        .set_title("Select Project Folder")
        .pick_folder();

    if let Some(path) = folder {
        tracing::info!("Selected folder: {:?}", path);

        // Create scanner and scan for markdown files
        match Scanner::new(path.clone()) {
            Ok(scanner) => match scanner.scan() {
                Ok(files) => {
                    tracing::info!("Found {} markdown files", files.len());

                    // Build tree structure
                    let tree_nodes = scanner.build_tree(&files);
                    tracing::info!(
                        "Built tree with {} nodes (files + directories)",
                        tree_nodes.len()
                    );

                    // Update app state
                    if let Ok(mut callback_state) = state.lock() {
                        callback_state.scanner = Some(scanner);
                        callback_state.files = files.clone();
                        callback_state.tree_builder.clear();
                    }

                    // Update UI
                    if let Some(ui) = ui_weak.upgrade() {
                        update_file_tree(&ui, &tree_nodes, state);
                        load_readme_if_exists(&ui, &files, state);
                    } else {
                        tracing::error!("Failed to upgrade UI weak reference");
                    }
                }
                Err(e) => {
                    tracing::error!("Failed to scan folder: {}", e);
                }
            },
            Err(e) => {
                tracing::error!("Failed to create scanner: {}", e);
            }
        }
    } else {
        tracing::info!("Folder selection cancelled");
    }
}

/// Handle directory toggle callback
///
/// Expands or collapses a directory in the file tree.
pub fn handle_directory_toggle(
    ui_weak: &slint::Weak<crate::MainWindow>,
    state: &Arc<Mutex<CallbackState>>,
    index: i32,
) {
    tracing::info!("Directory toggled at index: {}", index);

    if let Some(ui) = ui_weak.upgrade() {
        let visible_tree = ui.get_file_tree();

        if let Some(clicked_item) = visible_tree.row_data(index as usize) {
            let clicked_path = clicked_item.path.to_string();

            // Update expansion state
            if let Ok(mut callback_state) = state.lock() {
                let is_expanded = callback_state.tree_builder.toggle_directory(&clicked_path);
                tracing::info!(
                    "{} directory: {}",
                    if is_expanded { "Expanded" } else { "Collapsed" },
                    clicked_path
                );

                // Rebuild tree with current expansion states
                if let Some(ref scanner) = callback_state.scanner {
                    let mut tree_nodes = scanner.build_tree(&callback_state.files);
                    callback_state
                        .tree_builder
                        .apply_expansion_states(&mut tree_nodes);

                    let filtered_nodes = callback_state.tree_builder.filter_tree_nodes(&tree_nodes);
                    update_file_tree_from_nodes(&ui, &filtered_nodes);
                }
            }
        }
    }
}

/// Handle file selection callback
///
/// Loads and displays the selected file content.
pub fn handle_file_selected(
    ui_weak: &slint::Weak<crate::MainWindow>,
    state: &Arc<Mutex<CallbackState>>,
    path: slint::SharedString,
) {
    tracing::info!("File selected: {}", path);

    let path_str = path.to_string();
    let path_buf = PathBuf::from(&path_str);

    // Load the file content
    match FileManager::load_file_content(&path_buf) {
        Ok(content) => {
            tracing::info!("Loaded file: {} ({} bytes)", path_str, content.len());

            if let Some(ui) = ui_weak.upgrade() {
                ui.set_current_content(content.into());

                // Get the file name for the tab
                let file_name = path_buf
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Unknown")
                    .to_string();

                let is_readme = file_name.eq_ignore_ascii_case("readme.md");

                // Open or switch to tab
                if let Ok(mut callback_state) = state.lock() {
                    let (tab_index, _is_new) =
                        callback_state.file_manager.open_file(path_buf, is_readme);

                    update_tabs(&ui, &callback_state.file_manager);
                    ui.set_current_tab_index(tab_index as i32);
                    ui.set_current_file_path(path.clone());

                    tracing::info!("Switched to tab {} (index {})", file_name, tab_index);
                }
            }
        }
        Err(e) => {
            tracing::error!("Failed to read file {}: {}", path_str, e);
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_current_content(format!("Error loading file: {}", e).into());
            }
        }
    }
}

/// Handle tab selection callback
///
/// Switches to the selected tab and loads its content.
pub fn handle_tab_selected(
    ui_weak: &slint::Weak<crate::MainWindow>,
    state: &Arc<Mutex<CallbackState>>,
    index: i32,
) {
    tracing::info!("Tab selected: {}", index);

    if let Some(ui) = ui_weak.upgrade() {
        if let Ok(callback_state) = state.lock() {
            if let Some(tab) = callback_state.file_manager.get_tab(index as usize) {
                let path_str = tab.path.display().to_string();

                tracing::info!("Loading file from tab: {}", path_str);

                match FileManager::load_file_content(&tab.path) {
                    Ok(content) => {
                        tracing::info!(
                            "Loaded file from tab: {} ({} bytes)",
                            path_str,
                            content.len()
                        );

                        ui.set_current_content(content.into());
                        ui.set_current_tab_index(index);
                        ui.set_current_file_path(path_str.into());
                    }
                    Err(e) => {
                        tracing::error!("Failed to read file from tab {}: {}", path_str, e);
                        ui.set_current_content(format!("Error loading file: {}", e).into());
                    }
                }
            } else {
                tracing::error!("Tab index {} not found", index);
            }
        }
    }
}

/// Handle tab close callback
///
/// Closes the specified tab and switches to another if needed.
pub fn handle_tab_closed(
    ui_weak: &slint::Weak<crate::MainWindow>,
    state: &Arc<Mutex<CallbackState>>,
    index: i32,
) {
    tracing::info!("Tab closed: {}", index);

    if let Some(ui) = ui_weak.upgrade() {
        let current_index = ui.get_current_tab_index();

        if let Ok(mut callback_state) = state.lock() {
            let new_index = callback_state
                .file_manager
                .close_tab(index as usize, current_index as usize);

            tracing::info!(
                "Closing tab at index {}, {} tabs remaining",
                index,
                callback_state.file_manager.tab_count()
            );

            update_tabs(&ui, &callback_state.file_manager);

            match new_index {
                Some(idx) => {
                    // Load the new active tab's content
                    if let Some(tab) = callback_state.file_manager.get_tab(idx) {
                        match FileManager::load_file_content(&tab.path) {
                            Ok(content) => {
                                ui.set_current_content(content.into());
                                ui.set_current_tab_index(idx as i32);
                                tracing::info!("Switched to tab at index {}", idx);
                            }
                            Err(e) => {
                                tracing::error!("Failed to load tab content: {}", e);
                            }
                        }
                    }
                }
                None => {
                    // No tabs left, show welcome message
                    ui.set_current_content(
                        "# Welcome to Docunator\n\nAll tabs closed. Select a file to view.".into(),
                    );
                    ui.set_current_tab_index(0);
                }
            }
        }
    }
}

/// Update the file tree in the UI
fn update_file_tree(
    ui: &crate::MainWindow,
    tree_nodes: &[crate::scanner::TreeNode],
    state: &Arc<Mutex<CallbackState>>,
) {
    if let Ok(callback_state) = state.lock() {
        let filtered_nodes = callback_state.tree_builder.filter_tree_nodes(tree_nodes);
        update_file_tree_from_nodes(ui, &filtered_nodes);
    }
}

/// Update the file tree from filtered nodes
fn update_file_tree_from_nodes(ui: &crate::MainWindow, nodes: &[crate::scanner::TreeNode]) {
    let file_items: Vec<_> = nodes
        .iter()
        .map(|node| crate::FileItem {
            name: node.name.clone().into(),
            path: node.path.display().to_string().into(),
            is_directory: node.is_directory,
            is_readme: node.is_readme,
            depth: node.depth as i32,
            is_expanded: node.is_expanded,
        })
        .collect();

    tracing::info!("Updating UI with {} tree items", file_items.len());

    let model = std::rc::Rc::new(slint::VecModel::from(file_items));
    ui.set_file_tree(model.into());
}

/// Load README.md if it exists in the files list
fn load_readme_if_exists(
    ui: &crate::MainWindow,
    files: &[crate::scanner::MarkdownFile],
    state: &Arc<Mutex<CallbackState>>,
) {
    if let Some(readme) = files.iter().find(|f| f.is_readme) {
        match FileManager::load_file_content(&readme.path) {
            Ok(content) => {
                tracing::info!("Loaded README.md ({} bytes)", content.len());

                ui.set_current_content(content.into());

                // Create a tab for README
                if let Ok(mut callback_state) = state.lock() {
                    callback_state
                        .file_manager
                        .open_file(readme.path.clone(), true);
                    update_tabs(ui, &callback_state.file_manager);
                    ui.set_current_tab_index(0);
                    ui.set_current_file_path(readme.path.display().to_string().into());
                }

                tracing::info!("UI updated successfully");
            }
            Err(e) => {
                tracing::error!("Failed to read README.md: {}", e);
                ui.set_current_content(format!("Error loading README.md: {}", e).into());
            }
        }
    } else {
        // No README, show file list
        let mut content = String::from("# Project Files\n\n");
        content.push_str(&format!("Found {} markdown files:\n\n", files.len()));
        for file in files {
            content.push_str(&format!("- {}\n", file.name));
        }
        ui.set_current_content(content.into());
        tracing::info!("No README.md found, showing file list");
    }
}

/// Update tabs in the UI
fn update_tabs(ui: &crate::MainWindow, file_manager: &FileManager) {
    let tabs: Vec<_> = file_manager
        .get_tabs()
        .iter()
        .map(|tab| crate::TabItem {
            title: tab.title.clone().into(),
            path: tab.path.display().to_string().into(),
            is_pinned: tab.is_pinned,
        })
        .collect();

    let tabs_model = std::rc::Rc::new(slint::VecModel::from(tabs));
    ui.set_open_tabs(tabs_model.into());
}
