use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigMasterError {
    #[error("could not read config file: {0}")]
    Io(#[from] std::io::Error),

    #[error("could not parse config : {0}")]
    Parse(#[from] serde_json::Error),
}
