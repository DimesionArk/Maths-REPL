use super::Token::*;
use super::*;
use crate::interpreter::Expr;

// no need to check combinations of tokens, as the code is such that each
// token gathering is independent

#[test]
fn idividual_token_test() {
	let items: &str = "+-*/!^,=<>_(){}[]|";
	let mut lexer: Lexer = Lexer::new(&[]);
	let tokens: Vec<Token> = lexer.tokenise(items).unwrap();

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
	for n in 1..=9999 {
		for shift in 0..=14 {
			let num: f64 = f64::from(n) * f64::from(10).powf((shift - 7) as f64);
			let input: String = num.to_string();
			let mut lexer: Lexer = Lexer::new(&[]);
			let _ = lexer
				.lex_literal(&mut Buffer::from(input.as_str()))
				.unwrap();

			assert_eq!(lexer.tokens.len(), 1);

			let Some(Literal(val, shifter)) = lexer.tokens.pop() else {
				unreachable!()
			};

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
	let items: &str = "e, PI, Pi, pi, i, sqrt, rt, ln, log, sin, cos, tan, arcsin, 
    arccos, arctan, abs";
	let mut lexer: Lexer = Lexer::new(&[]);
	let mut buf: Buffer<'_> = Buffer::from(items);

	for _ in 0..16 {
		lexer.lex_alphabetic_token(&mut buf);
		let _ = buf.next();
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
	let mut func: Function = Function {
		name: "".to_string(),
		params: vec!["x".to_string()],
		equation: Expr::ImaginaryNumber,
	};
	for letter in ('A'..='Z').chain('a'..'e').chain('f'..'i').chain('j'..'z') {
		let name: String = letter.to_string();
		func.name = name.clone();
		let functions: &[Function; 1] = &[func.clone()];
		let tokens: Vec<Token> = {
			let mut lexer = Lexer::new(functions);
			lexer.tokenise(&name).unwrap()
		};

		assert_eq!(tokens, vec![FuncRef(func.clone())]);
	}
}

#[test]
fn custom_var_test() {
	let funcs: &[Function; 0] = &[];
	for letter in ('A'..='Z').chain('a'..'e').chain('f'..'i').chain('j'..'z') {
		let var: String = letter.to_string();
		let mut lexer: Lexer = Lexer::new(funcs);
		lexer.lex_alphabetic_token(&mut Buffer::from(var.as_str()));

		assert_eq!(lexer.tokens.clone(), vec![VarRef(var.clone())]);

		lexer.tokens.clear();
		let var: String = format!("{}1", letter);
		lexer.lex_alphabetic_token(&mut Buffer::from(var.as_str()));

		assert_eq!(lexer.tokens.clone(), vec![VarRef(var.clone())]);

		lexer.tokens.clear();
		let var = "a12".to_string();
		lexer.lex_alphabetic_token(&mut Buffer::from(var.as_str()));

		assert_eq!(lexer.tokens.clone(), vec![VarRef(var.clone())])
	}
}

#[test]
fn unexpected_char() {
	let item: String = ";".to_string();
	let mut lexer: Lexer = Lexer::new(&[]);

	let error: Error = lexer.tokenise(&item).unwrap_err();

	assert_eq!(error, Error::UnexpectedChar(';'));
}

#[test]
fn multiple_decimal_places() {
	let item: String = "3.1.4".to_string();

	let mut lexer: Lexer = Lexer::new(&[]);

	let error: Error = lexer.tokenise(&item).unwrap_err();

	assert_eq!(error, Error::MultipleDecimalPlaces);
}

#[test]
fn touching_constants() {
	let equation: &str = "e ^ iPi";
	let mut lexer: Lexer = Lexer::new(&[]);

	let tokens = lexer.tokenise(equation).unwrap();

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
