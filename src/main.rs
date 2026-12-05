mod config_io;
mod errors;
mod models;

use errors::ConfigMasterError;
use std::io::{self, Write};

fn read_terminal_value(prompt: &str) -> io::Result<String> {
    print!("{prompt}");
    io::stdout().flush()?;

    let mut value = String::new();
    io::stdin().read_line(&mut value)?;
    Ok(value.trim().to_string())
}

fn main() -> Result<(), ConfigMasterError> {
    let path = std::path::Path::new("config").join("settings.json");
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut config = config_io::load(&path)?;

    if args.is_empty() {
        let field = read_terminal_value("Field (theme, max_items, tags): ")?;

        if field.is_empty() {
            println!("No field entered.");
            return Ok(());
        }

        let value = read_terminal_value("Value: ")?;

        update_config(&mut config, &field, &value)?;
        config_io::save(&path, &config)?;
        println!("Updated config/settings.json");
    } else {
        match args[0].as_str() {
            "get" => {
                if let Some(field) = args.get(1) {
                    match field.as_str() {
                        "theme" => println!("{}", config.theme),
                        "max_items" => println!("{}", config.max_items),
                        "tags" => println!("{}", config.tags.join(", ")),
                        _ => println!("Unknown field: {field}"),
                    }
                } else {
                    println!("theme: {}", config.theme);
                    println!("max_items: {}", config.max_items);
                    println!("tags: {}", config.tags.join(", "));
                }
            }
            "set" => {
                let Some(field) = args.get(1) else {
                    println!("Usage: rust-cli set <theme|max_items|tags> <value>");
                    return Ok(());
                };
                let Some(value) = args.get(2) else {
                    println!("Usage: rust-cli set <theme|max_items|tags> <value>");
                    return Ok(());
                };

                update_config(&mut config, field, value)?;
                config_io::save(&path, &config)?;
                println!("Updated config/settings.json");
            }
            _ => println!("Usage: rust-cli <get|set> [field] [value]"),
        }
    }

    Ok(())
}

fn update_config(
    config: &mut models::Config,
    field: &str,
    value: &str,
) -> Result<(), ConfigMasterError> {
    match field {
        "theme" => config.theme = value.to_string(),
        "max_items" => {
            config.max_items = value
                .parse::<u32>()
                .map_err(|_| ConfigMasterError::InvalidMaxItems(value.to_string()))?;
        }
        "tags" => {
            config.tags = value
                .split(',')
                .map(str::trim)
                .filter(|tag| !tag.is_empty())
                .map(str::to_string)
                .collect();
        }
        _ => return Err(ConfigMasterError::UnknownField(field.to_string())),
    }

    Ok(())
}
