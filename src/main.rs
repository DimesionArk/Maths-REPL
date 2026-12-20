use maths_REPL::*;

fn main() {
	let equation: &str = "9 * 3 * 4 + 2";
	let mut interface = Interface::new();
	let tokens = interface.parse(equation);

	println!("{tokens:#?}");

	let value = update_settings();

	println!("{:?}", value);

	get_settings();
}
