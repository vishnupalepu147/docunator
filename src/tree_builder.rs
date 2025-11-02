//! Tree structure building and filtering for file navigation
//!
//! This module handles the construction and filtering of hierarchical file trees
//! for display in the UI, managing expansion states and visibility.

use crate::scanner::TreeNode;
use std::collections::HashSet;

/// Manages tree expansion state and filtering
pub struct TreeBuilder {
    expanded_dirs: HashSet<String>,
}

impl TreeBuilder {
    /// Create a new tree builder
    pub fn new() -> Self {
        Self {
            expanded_dirs: HashSet::new(),
        }
    }

    /// Toggle expansion state of a directory
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the directory to toggle
    ///
    /// # Returns
    ///
    /// `true` if the directory is now expanded, `false` if collapsed
    pub fn toggle_directory(&mut self, path: &str) -> bool {
        if self.expanded_dirs.contains(path) {
            self.expanded_dirs.remove(path);
            false
        } else {
            self.expanded_dirs.insert(path.to_string());
            true
        }
    }

    /// Check if a directory is expanded
    #[allow(dead_code)]
    pub fn is_expanded(&self, path: &str) -> bool {
        self.expanded_dirs.contains(path)
    }

    /// Apply expansion states to a tree
    ///
    /// # Arguments
    ///
    /// * `nodes` - Mutable slice of tree nodes to update
    pub fn apply_expansion_states(&self, nodes: &mut [TreeNode]) {
        for node in nodes {
            if node.is_directory {
                let node_path = node.path.display().to_string();
                node.is_expanded = self.expanded_dirs.contains(&node_path);
            }
        }
    }

    /// Filter tree nodes based on expansion state
    ///
    /// Only shows nodes whose parents are all expanded. This creates a
    /// flattened list suitable for display with proper indentation.
    ///
    /// # Arguments
    ///
    /// * `nodes` - Slice of tree nodes to filter
    ///
    /// # Returns
    ///
    /// A filtered vector containing only visible nodes
    ///
    /// # Examples
    ///
    /// ```
    /// use docunator::tree_builder::TreeBuilder;
    /// use docunator::scanner::TreeNode;
    /// use std::path::PathBuf;
    ///
    /// let builder = TreeBuilder::new();
    /// let nodes = vec![
    ///     TreeNode {
    ///         name: "dir1".to_string(),
    ///         path: PathBuf::from("/dir1"),
    ///         is_directory: true,
    ///         is_readme: false,
    ///         is_expanded: false,
    ///         depth: 1,
    ///         children: vec![],
    ///     },
    /// ];
    ///
    /// let filtered = builder.filter_tree_nodes(&nodes);
    /// assert_eq!(filtered.len(), 1);
    /// ```
    pub fn filter_tree_nodes(&self, nodes: &[TreeNode]) -> Vec<TreeNode> {
        let mut result = Vec::new();
        let mut collapsed_parent_depth: Option<usize> = None;

        for node in nodes {
            // Check if this node should be visible
            let should_show = match collapsed_parent_depth {
                None => true, // No collapsed parent, show it
                Some(parent_depth) => {
                    // If we're at same or shallower depth, we've left the collapsed section
                    if node.depth <= parent_depth {
                        collapsed_parent_depth = None;
                        true
                    } else {
                        // Still inside collapsed parent
                        false
                    }
                }
            };

            if should_show {
                result.push(node.clone());

                // If this is a collapsed directory, mark it
                if node.is_directory && !node.is_expanded {
                    collapsed_parent_depth = Some(node.depth);
                }
            }
        }

        result
    }

    /// Get all expanded directory paths
    #[allow(dead_code)]
    pub fn get_expanded_dirs(&self) -> &HashSet<String> {
        &self.expanded_dirs
    }

    /// Clear all expansion states
    pub fn clear(&mut self) {
        self.expanded_dirs.clear();
    }
}

impl Default for TreeBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn create_test_node(name: &str, depth: usize, is_dir: bool, is_expanded: bool) -> TreeNode {
        TreeNode {
            name: name.to_string(),
            path: PathBuf::from(format!("/{}", name)),
            is_directory: is_dir,
            is_readme: false,
            is_expanded,
            depth,
            children: vec![],
        }
    }

    #[test]
    fn test_toggle_directory() {
        let mut builder = TreeBuilder::new();

        // First toggle expands
        assert!(builder.toggle_directory("/dir1"));
        assert!(builder.is_expanded("/dir1"));

        // Second toggle collapses
        assert!(!builder.toggle_directory("/dir1"));
        assert!(!builder.is_expanded("/dir1"));
    }

    #[test]
    fn test_filter_tree_nodes() {
        let builder = TreeBuilder::new();

        let nodes = vec![
            create_test_node("root", 0, true, true),
            create_test_node("child1", 1, false, false),
            create_test_node("child2", 1, true, false),
            create_test_node("grandchild", 2, false, false),
            create_test_node("sibling", 0, false, false),
        ];

        let filtered = builder.filter_tree_nodes(&nodes);

        // Should show root, child1, child2 (collapsed), and sibling
        // Should NOT show grandchild (parent is collapsed)
        assert_eq!(filtered.len(), 4);
        assert_eq!(filtered[0].name, "root");
        assert_eq!(filtered[1].name, "child1");
        assert_eq!(filtered[2].name, "child2");
        assert_eq!(filtered[3].name, "sibling");
    }

    #[test]
    fn test_apply_expansion_states() {
        let mut builder = TreeBuilder::new();
        builder.toggle_directory("/dir1");

        let mut nodes = vec![
            create_test_node("dir1", 0, true, false),
            create_test_node("dir2", 0, true, false),
        ];

        builder.apply_expansion_states(&mut nodes);

        assert!(nodes[0].is_expanded);
        assert!(!nodes[1].is_expanded);
    }
}
