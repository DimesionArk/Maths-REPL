use super::Token::*;
use super::*;
use crate::Interface;
use crate::interpreter::Expr;

// no need to check combinations of tokens, as the code is such that each
// token gathering is independent

#[test]
fn idividual_token_test() {
	let items: &str = "+-*/!^,=<>_(){}[]|";
	let funcs: Vec<Function> = Vec::new();
	let mut lexer: Lexer = Lexer::new(items, &funcs);
	let tokens: Vec<Token> = lexer.tokenise().unwrap();

	assert_eq!(
		tokens,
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
	for n in 1..=99 {
		for shift in 0..=14 {
			let num: f64 = f64::from(n) * f64::from(10).powf((shift - 7) as f64);
			let input: String = num.to_string();
			let funcs: Vec<Function> = Vec::new();
			let mut lexer: Lexer = Lexer::new(&input, &funcs);
			let _ = lexer.lex_literal().unwrap();

			assert_eq!(lexer.tokens.len(), 1);

			let Some(Literal(val, shifter)) = lexer.tokens.pop() else {
				unreachable!()
			};

			println!("{}, {}, {}, {}, {}", input, n, shift - 7, val, shifter);

			let mut val: String = val.to_string();
			let mut zeros: String = String::new();
			if shifter < 0 {
				for _ in 1..=(-shifter - (val.len() - 1) as i128) {
					zeros.push('0');
				}
				val = zeros + val.as_str();
				let i: usize = (val.len() as i128 + shifter) as usize;
				val.insert(i, '.');
			} else if shifter > 0 {
				for _ in 1..=shifter {
					zeros.push('0');
				}
				val = val + zeros.as_str();
			}

			assert_eq!(input, val)
		}
	}
}

#[test]
fn predefined_func_var_test() {
	let items: String = String::from(
		"e, PI, Pi, pi, i, sqrt, rt, ln, log, sin, cos, tan, arcsin, 
    arccos, arctan, abs",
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
			ArcSine,
			ArcCosine,
			ArcTangent,
			AbsoluteValue
		]
	);
}

#[test]
fn custom_func_test() {
	let mut interface: Interface = Interface::new();
	interface.add_function("".to_string(), vec!["x".to_string()], Expr::ImaginaryNumber);
	for letter in ('A'..='Z').chain('a'..'e').chain('f'..'i').chain('j'..'z') {
		let name: String = letter.to_string();
		interface.functions[0].name = name.clone();
		let tokens: Vec<Token> = interface.tokenise(&name).unwrap();

		assert_eq!(tokens, vec![FuncRef(interface.get_functions()[0].clone()),],);
	}
}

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

#[test]
fn unexpected_char() {
	let item: String = ";".to_string();
	let funcs: Vec<Function> = Vec::new();
	let mut lexer: Lexer = Lexer::new(&item, &funcs);

	let error: Error = lexer.tokenise().unwrap_err();

	assert_eq!(error, Error::UnexpectedChar(';'));
}

#[test]
fn multiple_decimal_places() {
	let item: String = "3.1.4".to_string();
	let funcs: Vec<Function> = Vec::new();
	let mut lexer: Lexer = Lexer::new(&item, &funcs);

	let error: Error = lexer.tokenise().unwrap_err();

	assert_eq!(error, Error::MultipleDecimalPlaces);
}

#[test]
fn touching_constants() {
	let equation: &str = "e ^ iPi";
	let funcs: Vec<Function> = Vec::new();
	let mut lexer: Lexer = Lexer::new(equation, &funcs);

	let tokens = lexer.tokenise().unwrap();

	assert_eq!(
		tokens,
		vec![
			Token::EulersNumber,
			Token::Exponent,
			Token::ImaginaryNumber,
			Token::Pi
		]
	);
}
