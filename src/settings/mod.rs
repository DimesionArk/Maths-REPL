use crate::{lexer::Lexer, parser::Parser};

use super::{Expr, Function, Interface};
use serde::{Deserialize, Serialize};
use std::{
	fs::{self, File},
	io::Write,
};
use toml::{self};

const CONFIG_PATH: &str = "./src/settings/config.toml";
const ENVIROMENTS_PATH: &str = "./src/settings/enviroments/";

pub static mut CONFIG: Settings = Settings::new();

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Settings {
	pub output_type: OutputType,
	pub angle_unit: AngleUnit,
	pub complex_values: bool,
	pub expand_functions: bool,
	pub inline_variables: bool,
}

impl Settings {
	const fn new() -> Self {
		Settings {
			output_type: OutputType::Standard,
			angle_unit: AngleUnit::Radians,
			complex_values: true,
			expand_functions: false,
			inline_variables: false,
		}
	}
}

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

#[derive(Debug, Serialize, Deserialize)]
struct Enviroment {
	settings: Settings,
	variables: Vec<(String, Expr)>,
	functions: Vec<Function>,
}

pub fn save_enviroment(name: &str, interface: Interface) {
	let settings: Settings;
	unsafe {
		settings = CONFIG;
	}

	let env = Enviroment {
		settings,
		variables: interface.variables,
		functions: interface.functions,
	};

	let data: String = toml::to_string_pretty(&env).unwrap();
	let mut file: File = fs::File::create(format!("{}{}", ENVIROMENTS_PATH, name)).unwrap();
	file.write_all(data.as_bytes()).unwrap();
}

pub fn load_enviroment(name: &str) -> Interface<'_> {
	let data: String = fs::read_to_string(format!("{}{}", ENVIROMENTS_PATH, name)).unwrap();
	let env: Enviroment = toml::from_str(&data).unwrap();

	unsafe {
		CONFIG = env.settings;
	}

	Interface {
		functions: env.functions,
		variables: env.variables,
		current: false,
		lexer: Lexer::new(&[]),
		parser: Parser::new(),
	}
}

pub fn delete_eviroment(name: &str) {
	fs::remove_file(format!("{}{}", ENVIROMENTS_PATH, name)).unwrap();
}
