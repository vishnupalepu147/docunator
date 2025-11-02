use thiserror::Error;

/// Core error types for Docunator
#[derive(Error, Debug)]
pub enum DocunatorError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("File not found: {0}")]
    FileNotFound(String),

    /// Invalid markdown syntax
    #[allow(dead_code)]
    #[error("Invalid markdown: {0}")]
    InvalidMarkdown(String),

    /// Search operation failed
    #[allow(dead_code)]
    #[error("Search error: {0}")]
    SearchError(String),

    #[error("UI error: {0}")]
    UiError(String),

    #[error("Git error: {0}")]
    #[cfg(feature = "git-integration")]
    GitError(#[from] git2::Error),

    #[error("File watcher error: {0}")]
    WatcherError(#[from] notify::Error),

    #[error("Regex error: {0}")]
    RegexError(#[from] regex::Error),
}

pub type Result<T> = std::result::Result<T, DocunatorError>;
