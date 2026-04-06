use thiserror::Error;

#[derive(Error, Debug)]
pub enum PhubError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Failed to parse response: {0}")]
    Parse(String),

    #[error("External command failed: {0}")]
    Command(String),

    #[error("Dependency not found: {0} (please install it)")]
    MissingDep(String),
}

pub type Result<T> = std::result::Result<T, PhubError>;
