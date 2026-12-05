mod models;

mod errors;

mod config_io;

use models::Config;
use errors::ConfigMasterError;


fn main() -> Result<(), ConfigMasterError> {

    let path = std::path::Path::new("config").join("settings.json");
    let args: Vec<String> = std::env::args().collect();

    let mut config = config_io::load(&path)?;

    match args.get(1).map(|s| s.as_str()) {
    Some("get") => {
        match args.get(2).map(|s| s.as_str()) {
            Some("theme") => println!("{}", config.theme),
            Some("max_items") => println!("{}", config.max_items),
            _ => println!("Unknown field"),
        }
    }
    Some("set") => {
        if let (Some(field), Some(value)) = (args.get(2), args.get(3)) {
            match field.as_str() {
                "theme" => config.theme = value.clone(),
                "max_items" => {
                    config.max_items = value.parse().unwrap_or(config.max_items);
                }
                _ => {}
            }
            config_io::save(&path, &config)?;
        }
    }
    _ => println!("usage: configmaster <get|set> <field> [value]"),
}
    Ok(())

}