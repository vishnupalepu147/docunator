use crate::error::{DocunatorError, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Represents a markdown file in the project
#[derive(Debug, Clone)]
pub struct MarkdownFile {
    pub path: PathBuf,
    pub relative_path: PathBuf,
    pub name: String,
    pub is_readme: bool,
}

/// Represents a node in the file tree
#[derive(Debug, Clone)]
pub struct TreeNode {
    pub name: String,
    pub path: PathBuf,
    pub is_directory: bool,
    pub is_readme: bool,
    pub is_expanded: bool,
    pub depth: usize,
    /// Children nodes (reserved for future hierarchical tree implementation)
    #[allow(dead_code)]
    pub children: Vec<TreeNode>,
}

/// Scans a directory recursively for markdown files
pub struct Scanner {
    root_path: PathBuf,
}

impl Scanner {
    /// Create a new scanner for the given root directory
    pub fn new(root_path: PathBuf) -> Result<Self> {
        if !root_path.exists() {
            return Err(DocunatorError::FileNotFound(
                root_path.display().to_string(),
            ));
        }

        if !root_path.is_dir() {
            return Err(DocunatorError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Path must be a directory",
            )));
        }

        Ok(Self { root_path })
    }

    /// Scan the directory and return all markdown files
    pub fn scan(&self) -> Result<Vec<MarkdownFile>> {
        let mut files = Vec::new();

        for entry in WalkDir::new(&self.root_path)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();

            // Check if it's a markdown file
            if path.is_file() && self.is_markdown_file(path) {
                let relative_path = path
                    .strip_prefix(&self.root_path)
                    .map_err(|e| DocunatorError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?
                    .to_path_buf();

                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Unknown")
                    .to_string();

                let is_readme = name.eq_ignore_ascii_case("readme.md")
                    && relative_path.parent().map_or(true, |p| p.as_os_str().is_empty());

                files.push(MarkdownFile {
                    path: path.to_path_buf(),
                    relative_path,
                    name,
                    is_readme,
                });
            }
        }

        // Sort files: README.md first, then alphabetically
        files.sort_by(|a, b| {
            if a.is_readme {
                std::cmp::Ordering::Less
            } else if b.is_readme {
                std::cmp::Ordering::Greater
            } else {
                a.relative_path.cmp(&b.relative_path)
            }
        });

        Ok(files)
    }

    /// Check if a path is a markdown file
    fn is_markdown_file(&self, path: &Path) -> bool {
        path.extension()
            .and_then(|ext| ext.to_str())
            .map_or(false, |ext| {
                ext.eq_ignore_ascii_case("md") || ext.eq_ignore_ascii_case("markdown")
            })
    }

    /// Get the root path
    #[allow(dead_code)]
    pub fn root_path(&self) -> &Path {
        &self.root_path
    }
    
    /// Build a tree structure from the scanned files
    /// Returns a flattened list suitable for display with indentation
    pub fn build_tree(&self, files: &[MarkdownFile]) -> Vec<TreeNode> {
        // Build a hierarchical map: path -> Vec<TreeNode>
        // Key is the parent path, value is list of children
        let mut tree_map: HashMap<PathBuf, Vec<TreeNode>> = HashMap::new();
        
        // Insert root
        tree_map.insert(PathBuf::new(), Vec::new());
        
        // Process each file and build the hierarchy
        for file in files {
            let rel_path = &file.relative_path;
            
            // Add all parent directories to the map
            if let Some(parent) = rel_path.parent() {
                let mut current = PathBuf::new();
                for component in parent.components() {
                    let parent_of_current = current.clone();
                    current = current.join(component);
                    
                    // Ensure this directory exists in the map
                    if !tree_map.contains_key(&current) {
                        tree_map.insert(current.clone(), Vec::new());
                        
                        // Add directory node to its parent's children
                        let dir_name = component.as_os_str().to_string_lossy().to_string();
                        let dir_node = TreeNode {
                            name: dir_name,
                            path: self.root_path.join(&current),
                            is_directory: true,
                            is_readme: false,
                            is_expanded: false,
                            depth: current.components().count(),
                            children: Vec::new(),
                        };
                        
                        tree_map.get_mut(&parent_of_current)
                            .unwrap()
                            .push(dir_node);
                    }
                }
            }
            
            // Add the file to its parent directory
            let parent = rel_path.parent().unwrap_or(Path::new(""));
            let file_node = TreeNode {
                name: file.name.clone(),
                path: file.path.clone(),
                is_directory: false,
                is_readme: file.is_readme,
                is_expanded: false,
                depth: rel_path.components().count(),
                children: Vec::new(),
            };
            
            tree_map.get_mut(parent)
                .unwrap()
                .push(file_node);
        }
        
        // Sort each level: directories first, then files, alphabetically
        for children in tree_map.values_mut() {
            children.sort_by(|a, b| {
                match (a.is_directory, b.is_directory) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    _ => {
                        // Same type - README first, then alphabetically
                        if a.is_readme {
                            std::cmp::Ordering::Less
                        } else if b.is_readme {
                            std::cmp::Ordering::Greater
                        } else {
                            a.name.to_lowercase().cmp(&b.name.to_lowercase())
                        }
                    }
                }
            });
        }
        
        // Flatten the tree into a list for rendering
        fn flatten_tree(
            tree_map: &HashMap<PathBuf, Vec<TreeNode>>,
            root_path: &Path,
            parent_path: &Path,
            result: &mut Vec<TreeNode>,
        ) {
            if let Some(children) = tree_map.get(parent_path) {
                for child in children {
                    result.push(child.clone());
                    
                    // If it's a directory, recursively add its children
                    if child.is_directory {
                        let child_rel_path = child.path.strip_prefix(root_path)
                            .unwrap_or(&child.path);
                        flatten_tree(tree_map, root_path, child_rel_path, result);
                    }
                }
            }
        }
        
        let mut result = Vec::new();
        flatten_tree(&tree_map, &self.root_path, Path::new(""), &mut result);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_scanner_finds_markdown_files() -> anyhow::Result<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        // Create test files
        fs::write(root.join("README.md"), "# Root README")?;
        fs::write(root.join("test.md"), "# Test")?;
        fs::write(root.join("not-markdown.txt"), "Not markdown")?;

        let subdir = root.join("docs");
        fs::create_dir(&subdir)?;
        fs::write(subdir.join("guide.md"), "# Guide")?;

        let scanner = Scanner::new(root.to_path_buf())?;
        let files = scanner.scan()?;

        assert_eq!(files.len(), 3);
        assert!(files[0].is_readme);
        assert_eq!(files[0].name, "README.md");

        Ok(())
    }
}
