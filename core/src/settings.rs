use crate::data_types::Settings;
use std::{fs::File, io::Read};

fn create_default_app_config() {
    save(&Settings::default())
}

pub fn save(settings: &Settings) {
    let file = File::create("settings.json").expect("Failed to get file handle!");
    serde_json::to_writer(file, &settings).expect("Failed to crate file!")
}

pub fn load() -> Result<Settings, Box<dyn std::error::Error>> {
    let mut settings = Settings::default();
    match File::open("settings.json") {
        Ok(mut file) => {
            let mut temp = String::new();
            file.read_to_string(&mut temp)?;
            settings = serde_json::from_str(&temp).unwrap();
        }
        // TODO: Interactive tf path chooser
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                dbg!("[INFO] No settings found, creating default config.");
                create_default_app_config();
            }
        }
    }

    Ok(settings)
}
