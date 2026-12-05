use std::fs;
use std::path::Path;
use crate::models::Config;
use crate::errors::ConfigMasterError;

pub fn load(path: &Path) -> Result<Config, ConfigMasterError>{

    let contents = fs::read_to_string(path)?;
    let config: Config = serde_json::from_str(&contents)?;
    Ok(config)
}

pub fn save(path: &Path, config: &Config) -> Result<(), ConfigMasterError> {
    let json = serde_json::to_string_pretty(config)?;


    fs::write(path, json)?;

    Ok(())
}