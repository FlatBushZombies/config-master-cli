use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigMasterError {
    #[error("could not read config file: {0}")]
    Io(#[from] std::io::Error),

    #[error("could not parse config: {0}")]
    Parse(#[from] serde_json::Error),

    #[error("unknown config field: {0}")]
    UnknownField(String),

    #[error("invalid value for max_items: {0}")]
    InvalidMaxItems(String),
}
