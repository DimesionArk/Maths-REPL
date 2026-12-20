use maths_REPL::*;

fn main() {
	let equation: &str = "9 * 3 * 4 + 2";
	let mut interface = Interface::new();
	let _tokens = interface.parse(equation);

	save_settings();
}
