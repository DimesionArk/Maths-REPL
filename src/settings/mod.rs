use serde::{Serialize, Deserialize};
use serde_json;
use std::{fs::{self, File}, io::Write};

const CONFIG_PATH: &str = "./src/settings/config.json";

pub static mut CONFIG: Settings = Settings {
    output_type: OutputType::Standard,
    angle_unit: AngleUnit::Radians,
    complex_values: true,
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum OutputType {
    Standard,
    Decimal,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum AngleUnit {
    Radians,
    Degrees,
    Gradians,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Settings {
    output_type: OutputType,
    angle_unit: AngleUnit,
    complex_values: bool,
}


pub fn update_settings() {
    let mut settings: Settings;
    unsafe {
        settings = CONFIG;
    }
    let json_data: String = serde_json::to_string_pretty(&mut settings).unwrap();
    
    let mut file: File = fs::File::open(CONFIG_PATH).unwrap();
    file.write_all(json_data.as_bytes()).unwrap();    
}

pub fn get_settings() {
    let read: String = fs::read_to_string(CONFIG_PATH).unwrap();
    let settings: Settings = serde_json::from_str(&read).unwrap();

    unsafe {
        CONFIG = settings;
    }   
}