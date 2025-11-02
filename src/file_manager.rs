//! File loading and tab management functionality
//!
//! This module handles file I/O operations and tab state management for the UI.

use crate::error::{DocunatorError, Result};
use std::path::{Path, PathBuf};

/// Manages file loading and tab state
pub struct FileManager {
    open_tabs: Vec<TabInfo>,
}

/// Information about an open tab
#[derive(Debug, Clone)]
pub struct TabInfo {
    pub path: PathBuf,
    pub title: String,
    pub is_pinned: bool,
}

impl FileManager {
    /// Create a new file manager
    pub fn new() -> Self {
        Self {
            open_tabs: Vec::new(),
        }
    }

    /// Load file content from disk
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the file to load
    ///
    /// # Returns
    ///
    /// The file content as a string
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read
    pub fn load_file_content(path: &Path) -> Result<String> {
        std::fs::read_to_string(path).map_err(|e| {
            DocunatorError::Io(std::io::Error::new(
                e.kind(),
                format!("Failed to read file {}: {}", path.display(), e),
            ))
        })
    }

    /// Open a file in a new tab or switch to existing tab
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the file to open
    /// * `is_readme` - Whether this is a README file (pinned by default)
    ///
    /// # Returns
    ///
    /// A tuple of (tab_index, is_new_tab)
    pub fn open_file(&mut self, path: PathBuf, is_readme: bool) -> (usize, bool) {
        // Check if tab already exists
        if let Some(index) = self.find_tab_index(&path) {
            return (index, false);
        }

        // Create new tab
        let title = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Unknown")
            .to_string();

        let tab = TabInfo {
            path,
            title,
            is_pinned: is_readme,
        };

        // Insert README at the beginning, others at the end
        let index = if is_readme {
            self.open_tabs.insert(0, tab);
            0
        } else {
            self.open_tabs.push(tab);
            self.open_tabs.len() - 1
        };

        (index, true)
    }

    /// Close a tab at the given index
    ///
    /// # Arguments
    ///
    /// * `index` - Index of the tab to close
    ///
    /// # Returns
    ///
    /// The new active tab index, or None if no tabs remain
    pub fn close_tab(&mut self, index: usize, current_index: usize) -> Option<usize> {
        if index >= self.open_tabs.len() {
            return Some(current_index);
        }

        self.open_tabs.remove(index);

        if self.open_tabs.is_empty() {
            return None;
        }

        // Determine new active tab
        if current_index == index {
            // Closed the active tab
            Some(if index > 0 { index - 1 } else { 0 })
        } else if current_index > index {
            // Adjust index if we closed a tab before the active one
            Some(current_index - 1)
        } else {
            Some(current_index)
        }
    }

    /// Get all open tabs
    pub fn get_tabs(&self) -> &[TabInfo] {
        &self.open_tabs
    }

    /// Get tab at index
    pub fn get_tab(&self, index: usize) -> Option<&TabInfo> {
        self.open_tabs.get(index)
    }

    /// Find tab index by path
    fn find_tab_index(&self, path: &Path) -> Option<usize> {
        self.open_tabs.iter().position(|tab| tab.path == path)
    }

    /// Check if there are any open tabs
    #[allow(dead_code)]
    pub fn has_tabs(&self) -> bool {
        !self.open_tabs.is_empty()
    }

    /// Get the number of open tabs
    pub fn tab_count(&self) -> usize {
        self.open_tabs.len()
    }
}

impl Default for FileManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_file() {
        let mut manager = FileManager::new();
        let path1 = PathBuf::from("test1.md");
        let path2 = PathBuf::from("README.md");

        // Open regular file
        let (index1, is_new1) = manager.open_file(path1.clone(), false);
        assert_eq!(index1, 0);
        assert!(is_new1);
        assert_eq!(manager.tab_count(), 1);

        // Open README (should be inserted at beginning)
        let (index2, is_new2) = manager.open_file(path2.clone(), true);
        assert_eq!(index2, 0);
        assert!(is_new2);
        assert_eq!(manager.tab_count(), 2);

        // Open same file again (should return existing)
        let (index3, is_new3) = manager.open_file(path1.clone(), false);
        assert_eq!(index3, 1);
        assert!(!is_new3);
        assert_eq!(manager.tab_count(), 2);
    }

    #[test]
    fn test_close_tab() {
        let mut manager = FileManager::new();
        manager.open_file(PathBuf::from("test1.md"), false);
        manager.open_file(PathBuf::from("test2.md"), false);
        manager.open_file(PathBuf::from("test3.md"), false);

        // Close middle tab while it's active
        let new_index = manager.close_tab(1, 1);
        assert_eq!(new_index, Some(0));
        assert_eq!(manager.tab_count(), 2);

        // Close first tab while second is active
        let new_index = manager.close_tab(0, 1);
        assert_eq!(new_index, Some(0));
        assert_eq!(manager.tab_count(), 1);

        // Close last tab
        let new_index = manager.close_tab(0, 0);
        assert_eq!(new_index, None);
        assert_eq!(manager.tab_count(), 0);
    }
}
