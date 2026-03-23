use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Yaml error: {0}")]
    SerdeYmlError(#[from] serde_yaml::Error),

    #[error("Json error: {0}")]
    JsonError(#[from] serde_json::Error),
}
