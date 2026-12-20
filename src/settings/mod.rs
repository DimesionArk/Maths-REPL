use serde::{Deserialize, Serialize};
use toml::{self};
use std::{
	fs::{self, File},
	io::Write,
};

const CONFIG_PATH: &str = "./src/settings/config.toml";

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

pub fn save_settings() {
    File::options()
        .write(true)
        .create(true)
        .truncate(true)
        .open(CONFIG_PATH)
        .unwrap();

	let settings: Settings;
	unsafe {
		settings = CONFIG;
	}
    let data: String = toml::to_string_pretty(&settings).unwrap();

	let mut file: File = fs::File::create(CONFIG_PATH).unwrap();
    file.write_all(data.as_bytes()).unwrap();
}

pub fn get_saved_settings() {
	let read: String = fs::read_to_string(CONFIG_PATH).unwrap();
	let settings: Settings = toml::from_str(&read).unwrap();

	unsafe {
		CONFIG = settings;
	}
}
