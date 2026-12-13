use super::Token::*;
use super::*;

#[test]
fn idividual_token_test() {
	let items: &str = "+-*/!^,=<>_(){}[]|";
	let funcs: Vec<Function> = Vec::new();
	let mut lexer: Lexer = Lexer::new(items, &funcs);
	let tokens: &Vec<Token> = lexer.tokenise().unwrap();

	assert_eq!(
		tokens.clone(),
		vec![
			Add,
			Sub,
			Mul,
			Div,
			Factorial,
			Exponent,
			Comma,
			Equals,
			LessThan,
			GreaterThan,
			Underscore,
			LBrace,
			RBrace,
			LCurlyBrace,
			RCurlyBrace,
			LSquareBrace,
			RSquareBrace,
			Pipe
		]
	);
}

#[test]
fn literal_test() {
	for n in 0..=99999 {
		for shift in 0..=7 {
			let num: f64 = f64::from(n) / f64::from(10 ^ shift);
			let input: String = num.to_string();
			let funcs: Vec<Function> = Vec::new();
			let mut lexer: Lexer = Lexer::new(&input, &funcs);
			let _ = lexer.lex_literal().unwrap();

			assert_eq!(lexer.tokens, vec![Literal(num)]);
		}
	}
}

#[test]
fn predefined_func_var_test() {
	let items: String = String::from(
		"e, PI, Pi, pi, i, sqrt, rt, ln, log, sin, cos, tan, asin, 
    acos, atan, abs",
	);
	let funcs: Vec<Function> = Vec::new();
	let mut lexer: Lexer = Lexer::new(&items, &funcs);

	for _ in 0..16 {
		lexer.lex_alphabetic_token();
		let _ = lexer.input.next();
	}

	assert_eq!(
		lexer.tokens.clone(),
		vec![
			EulersNumber,
			Pi,
			Pi,
			Pi,
			ImaginaryNumber,
			Sqrt,
			Root,
			NaturalLog,
			Logarithm,
			Sine,
			Cosine,
			Tangent,
			Asine,
			Acosine,
			Atangent,
			AbsoluteValue
		]
	);
}

// #[test]
// fn custom_func_test() {
// 	todo!("create test for custom functions")
// }

#[test]
fn custom_var_test() {
	let funcs: Vec<Function> = Vec::new();
	for letter in ('A'..='Z').chain('a'..'e').chain('f'..'i').chain('j'..'z') {
		let var: String = letter.to_string();
		let mut lexer: Lexer = Lexer::new(&var, &funcs);
		lexer.lex_alphabetic_token();

		assert_eq!(lexer.tokens.clone(), vec![VarRef(var.clone())]);

		lexer.tokens.clear();
		let var: String = format!("{}1", letter);
		lexer.input = Buffer::from(var.as_str());
		lexer.lex_alphabetic_token();

		assert_eq!(lexer.tokens.clone(), vec![VarRef(var.clone())]);

		lexer.tokens.clear();
		let var = "a12".to_string();
		lexer.input = Buffer::from(var.as_str());
		lexer.lex_alphabetic_token();

		assert_eq!(lexer.tokens.clone(), vec![VarRef(var.clone())])
	}
}
