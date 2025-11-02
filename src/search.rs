use crate::error::Result;
use crate::scanner::MarkdownFile;
use regex::Regex;
use std::fs;

/// Represents a search result
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct SearchResult {
    pub file: MarkdownFile,
    pub line_number: usize,
    pub line_content: String,
    pub match_start: usize,
    pub match_end: usize,
}

/// Search engine for markdown files
pub struct SearchEngine {
    files: Vec<MarkdownFile>,
}

impl SearchEngine {
    /// Create a new search engine with the given files
    pub fn new(files: Vec<MarkdownFile>) -> Self {
        Self { files }
    }

    /// Search for a query string across all files
    #[allow(dead_code)]
    pub fn search(&self, query: &str, use_regex: bool) -> Result<Vec<SearchResult>> {
        if query.is_empty() {
            return Ok(Vec::new());
        }

        let mut results = Vec::new();

        if use_regex {
            let regex = Regex::new(query)?;
            for file in &self.files {
                results.extend(self.search_file_regex(file, &regex)?);
            }
        } else {
            let query_lower = query.to_lowercase();
            for file in &self.files {
                results.extend(self.search_file_text(file, &query_lower)?);
            }
        }

        Ok(results)
    }

    /// Search a single file using plain text matching
    #[allow(dead_code)]
    fn search_file_text(&self, file: &MarkdownFile, query: &str) -> Result<Vec<SearchResult>> {
        let content = fs::read_to_string(&file.path)?;
        let mut results = Vec::new();

        for (line_num, line) in content.lines().enumerate() {
            let line_lower = line.to_lowercase();
            if let Some(pos) = line_lower.find(query) {
                results.push(SearchResult {
                    file: file.clone(),
                    line_number: line_num + 1,
                    line_content: line.to_string(),
                    match_start: pos,
                    match_end: pos + query.len(),
                });
            }
        }

        Ok(results)
    }

    /// Search a single file using regex
    #[allow(dead_code)]
    fn search_file_regex(&self, file: &MarkdownFile, regex: &Regex) -> Result<Vec<SearchResult>> {
        let content = fs::read_to_string(&file.path)?;
        let mut results = Vec::new();

        for (line_num, line) in content.lines().enumerate() {
            if let Some(mat) = regex.find(line) {
                results.push(SearchResult {
                    file: file.clone(),
                    line_number: line_num + 1,
                    line_content: line.to_string(),
                    match_start: mat.start(),
                    match_end: mat.end(),
                });
            }
        }

        Ok(results)
    }

    /// Update the file list
    #[allow(dead_code)]
    pub fn update_files(&mut self, files: Vec<MarkdownFile>) {
        self.files = files;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use tempfile::TempDir;

    #[test]
    fn test_search_text() -> anyhow::Result<()> {
        let temp_dir = TempDir::new()?;
        let file_path = temp_dir.path().join("test.md");
        fs::write(&file_path, "# Hello World\n\nThis is a test.\nHello again!")?;

        let file = MarkdownFile {
            path: file_path.clone(),
            relative_path: PathBuf::from("test.md"),
            name: "test.md".to_string(),
            is_readme: false,
        };

        let engine = SearchEngine::new(vec![file]);
        let results = engine.search("hello", false)?;

        // Should find "hello" in line 1 and line 4
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].line_number, 1);
        assert_eq!(results[1].line_number, 4);

        Ok(())
    }

    #[test]
    fn test_search_regex() -> anyhow::Result<()> {
        let temp_dir = TempDir::new()?;
        let file_path = temp_dir.path().join("test.md");
        fs::write(&file_path, "Email: test@example.com\nAnother: user@test.org")?;

        let file = MarkdownFile {
            path: file_path.clone(),
            relative_path: PathBuf::from("test.md"),
            name: "test.md".to_string(),
            is_readme: false,
        };

        let engine = SearchEngine::new(vec![file]);
        let results = engine.search(r"\w+@\w+\.\w+", true)?;

        assert_eq!(results.len(), 2);

        Ok(())
    }
}
