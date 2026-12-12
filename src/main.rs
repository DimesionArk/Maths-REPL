use maths_REPL::{self, Interface};

fn main() {
	let equation: &str = "9a + log_2(4)";
	let mut interface = Interface::new();
	let tokens = interface.tokenise(equation);

	println!("{tokens:?}");
}
