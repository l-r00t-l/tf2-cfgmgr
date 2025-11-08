pub mod data_types;
pub mod settings;
pub mod utils;

use data_types::{Settings, CfgData, CfgMap};
use std::io;
use std::fs;
use std::path::{Path, PathBuf};

const MANAGED_CFGS_DIR: &str = ".cfg-mgr/";

pub fn discover_cfgs(settings: &Settings) -> io::Result<CfgMap> {
    let mut cfgs = CfgMap::new();
    let tf_path_str = &settings.tf_path;
    let tf_path = Path::new(&tf_path_str);
    if !tf_path.is_dir() {
        return Err(io::Error::new(io::ErrorKind::NotADirectory, "tf path is not a directory."))
    }
    let cfg_path = tf_path.join(MANAGED_CFGS_DIR);

    if cfg_path.is_dir() {
        for e in fs::read_dir(cfg_path)? {
            let e = e?;
            let cfg_path = e.path();
            let cfg_name = cfg_path.iter().last().unwrap().display();
            let cfg_raw = fs::read_to_string(cfg_path.join("data.json"));
            if !cfg_raw.is_ok() {
                eprintln!("[WARNING] Config data (data.json) does not exist in {cfg_name} directory.");
                continue;
            }
            let data_result: Result<CfgData, serde_json::Error> = serde_json::from_str(cfg_raw.unwrap().as_str());
            match data_result {
                Ok(data) => { cfgs.insert(cfg_name.to_string(), data); },
                Err(err) => panic!("Failed to read data.json from {cfg_name}: {err}"),
            }
        }
    } else {
        return Err(io::Error::new(io::ErrorKind::NotADirectory, "tf/.cfgs/ is not a directory."))
    }

    Ok(cfgs)
}

pub fn get_current_cfg_name() {
    todo!()
}

pub fn switch(config_name: String, cfg_map: &CfgMap, settings: &Settings) {
    // Figure out if the config actually exists in the managed cfgs directory
    // let cfg = cfg_map.get(&config_name);
    match cfg_map.get(&config_name) {
        Some(_) => {
            println!("[INFO] ok, found cfg");
        },
        None => {
            panic!("Config '{}' not found in the tracked configs directory.", config_name)
        }
    }

    let custom_path = Path::new(&settings.tf_path).join("custom");
    let cfg_path = Path::new(&settings.tf_path).join("cfg");

    let new_custom_path = Path::new(&settings.tf_path).join(MANAGED_CFGS_DIR).join(&config_name).join("custom");
    let new_cfg_path = Path::new(&settings.tf_path).join(MANAGED_CFGS_DIR).join(&config_name).join("cfg");

    if custom_path.exists() && new_custom_path.exists() {
        if utils::is_symlink_dir(custom_path.as_path()) {
            fs::remove_dir(&custom_path).expect("Failed to remove custom symlink.");
        } else {
            panic!("Current custom folder isn't a symlink to a directory, either create a tracked config with it or remove it.")
        }
    }

    if cfg_path.exists() && new_cfg_path.exists() {
        if utils::is_symlink_dir(cfg_path.as_path()) {
            fs::remove_dir(&cfg_path).expect("Failed to remove cfg symlink.");
        } else {
            panic!("Current cfg folder isn't a symlink to a directory, either create a tracked config with it or remove it.")
        }
    }
    // if !is_symlink_dir(custom_path.as_path()) {
    // } else if custom_path.exists() {
    //     std::fs::remove_file(&custom_path);
    // }

    // if !is_symlink_dir(cfg_path.as_path()) {
    //     panic!("Current cfg folder isn't a symlink to a directory, either create a tracked config with it or remove it.")
    // }else if cfg_path.exists() {
    //     std::fs::remove_file(&cfg_path);
    // }

    // TODO: Os dependant
    // std::fs::soft_link(original, link) // Depracated since windows is poo poo
    if new_custom_path.exists() {
        std::os::windows::fs::symlink_dir(new_custom_path, custom_path).unwrap();
    } else {
        println!("[INFO] The new cfg doesn't have custom directory defined, using the exisitng one (if one exists).")
    }
    if new_cfg_path.exists() {
        std::os::windows::fs::symlink_dir(new_cfg_path, cfg_path).unwrap();
    } else {
        println!("[INFO] The new cfg doesn't have cfg directory defined, using the exisitng one (if one exists).")
    }

    println!("Successfully switched to {config_name} cfg.");
}

pub fn init(path: Option<String>, author: String, description: String, alias: String) -> io::Result<()> {
    let path_actual = match path {
        None => { std::env::current_dir().expect("Failed to get cwd.")}
        Some(path) => { PathBuf::from(path) }
    };

    let name = path_actual.file_name().and_then(|os_str| os_str.to_str()).expect("Failed to cwd name.");
    // Check if there are cfg/ and custom/ dirs
    if !path_actual.join("/cfg/").exists() {
        println!("[WARNING] Dir '{}' doesn't contain the cfg/ folder", name);
    }

    if !path_actual.join("/custom/").exists() {
        println!("[WARNING] Dir '{}' doesn't contain the custom/ folder", name);
    }
    // let author = utils::get_input("Enter config author: ");
    // let description = utils::get_inputln("Enter config description: ");
    // let alias = utils::get_input("Enter config alias: ");

    let new_cfg = CfgData { description, author, alias };

    let json_cfg = serde_json::to_string(&new_cfg)?;
    fs::write(path_actual.join("data.json"), json_cfg)
}