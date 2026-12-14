use super::Expr::*;
use super::*;
use crate::Interface;
use crate::Token;

#[test]
fn independents_test() {
	let mut interface: Interface = Interface::new();
	interface.add_function(String::from("f"), vec![String::from("a")], ImaginaryNumber);

	let items: Vec<&str> = vec!["f(2)", "1", "a", "Pi", "e", "i", "(1)", "-4"];
	let mut values: Vec<Expr> = Vec::new();
	for item in items {
		let tokens: Vec<Token> = interface.tokenise(item).unwrap();
		let mut parser: Parser = Parser::new(tokens);
		let expr: Expr = parser.parse_independent().unwrap();
		values.push(expr);
	}

	assert_eq!(
		values,
		vec![
			FuncCall(String::from("f"), vec![Literal(2.0)],),
			Literal(1.0),
			VarRef(String::from("a")),
			Pi,
			EulersNumber,
			ImaginaryNumber,
			Primary(Box::new(Literal(1.0))),
			Unary(Box::new(Literal(4.0)))
		]
	);
}

#[test]
fn term_test() {
	let mut interface: Interface = Interface::new();

	let equation: &str = "3 + 2";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3.0)],
		local: 1,
	};

	let expr: Expr = parser.parse_term_rhs().unwrap();

	assert_eq!(expr, Add(Box::new(Literal(3.0)), Box::new(Literal(2.0))));

	let equation: &str = "3 - 2";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3.0)],
		local: 1,
	};

	let expr: Expr = parser.parse_term_rhs().unwrap();

	assert_eq!(expr, Sub(Box::new(Literal(3.0)), Box::new(Literal(2.0))));
}

#[test]
fn term_simplify() {
	let mut interface: Interface = Interface::new();

	let equation: &str = "3 + - 4";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new(tokens);
	let expr: Expr = parser.parse().unwrap();

	assert_eq!(expr, Sub(Box::new(Literal(3.0)), Box::new(Literal(4.0))),);

	let equation: &str = "3 - + 4";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3.0)],
		local: 1,
	};
	let expr: Expr = parser.parse_term_rhs().unwrap();

	assert_eq!(expr, Sub(Box::new(Literal(3.0)), Box::new(Literal(4.0))),);

	let equation: &str = "3 - - 4";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3.0)],
		local: 1,
	};
	let expr: Expr = parser.parse_term_rhs().unwrap();

	assert_eq!(expr, Add(Box::new(Literal(3.0)), Box::new(Literal(4.0))));

	let equation: &str = "3 + + 4";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3.0)],
		local: 1,
	};
	let expr: Expr = parser.parse_term_rhs().unwrap();

	assert_eq!(expr, Add(Box::new(Literal(3.0)), Box::new(Literal(4.0))));
}

#[test]
fn factor_test() {
	let mut interface: Interface = Interface::new();

	let equation: &str = "3 * 2";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3.0)],
		local: 1,
	};

	let expr: Expr = parser.parse_factor_rhs().unwrap();

	assert_eq!(expr, Mul(Box::new(Literal(3.0)), Box::new(Literal(2.0))));

	let equation: &str = "3 / 2";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3.0)],
		local: 1,
	};

	let expr: Expr = parser.parse_factor_rhs().unwrap();

	assert_eq!(expr, Div(Box::new(Literal(3.0)), Box::new(Literal(2.0))));
}

#[test]
fn mul_shorthand() {
	let mut interface: Interface = Interface::new();

	let equation: &str = "3(1)";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3.0)],
		local: 1,
	};

	let expr: Expr = parser.parse_factor_rhs().unwrap();

	assert_eq!(
		expr,
		Mul(
			Box::new(Literal(3.0)),
			Box::new(Primary(Box::new(Literal(1.0))))
		)
	);

	let equation: &str = "3sin(Pi)";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3.0)],
		local: 1,
	};

	let expr: Expr = parser.parse_factor_rhs().unwrap();

	assert_eq!(
		expr,
		Mul(Box::new(Literal(3.0)), Box::new(Sine(Box::new(Pi))))
	);
}

#[test]
fn exponent_test() {
	let mut interface: Interface = Interface::new();

	let equation: &str = "3 ^ 2";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3.0)],
		local: 1,
	};

	let expr: Expr = parser.parse_exponent_rhs().unwrap();

	assert_eq!(expr, Power(Box::new(Literal(3.0)), Box::new(Literal(2.0))));
}

#[test]
fn primary_test() {
	let mut interface: Interface = Interface::new();

	let equation: &str = "(3)";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new(tokens);
	let expr: Expr = parser.parse_primary().unwrap();

	assert_eq!(expr, Primary(Box::new(Literal(3.0)),),);
}

#[test]
fn alt_mul_shorthand() {
	let mut interface: Interface = Interface::new();

	let equation: &str = "(3)3";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new(tokens);
	let expr: Expr = parser.parse_primary().unwrap();

	assert_eq!(
		expr,
		Mul(
			Box::new(Primary(Box::new(Literal(3.0)))),
			Box::new(Literal(3.0))
		)
	);

	let equation: &str = "sqrt(4)2";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut paser: Parser = Parser::new(tokens);
	let expr: Expr = paser.parse_function().unwrap();

	assert_eq!(
		expr,
		Mul(
			Box::new(Root(Box::new(Literal(2.0)), Box::new(Literal(4.0)))),
			Box::new(Literal(2.0)),
		),
	);
}

#[test]
fn predefined_func_test() {
	let mut interface: Interface = Interface::new();

	let equation: &str = "sin(cos(tan(asin(acos(atan(log{2}(ln(abs(rt{2}(sqrt(4)))))))))))";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut paser: Parser = Parser::new(tokens);
	let expr: Expr = paser.parse_function().unwrap();

	assert_eq!(
		expr,
		Sine(Box::new(Cosine(Box::new(Tangent(Box::new(ASine(
			Box::new(ACosine(Box::new(ATangent(Box::new(Log(
				Box::new(Literal(2.0)),
				Box::new(Log(
					Box::new(EulersNumber),
					Box::new(Abs(Box::new(Root(
						Box::new(Literal(2.0)),
						Box::new(Root(Box::new(Literal(2.0)), Box::new(Literal(4.0))))
					))))
				))
			))))))
		)))))))
	);
}

#[test]
fn order_add_mul() {
	let mut interface: Interface = Interface::new();

	let equation: &str = "3 + 2 * 4";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new(tokens);
	let expr: Expr = parser.parse().unwrap();

	assert_eq!(
		expr,
		Add(
			Box::new(Literal(3.0)),
			Box::new(Mul(Box::new(Literal(2.0)), Box::new(Literal(4.0)))),
		)
	);

	let equation: &str = "2 * 4 + 3";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new(tokens);
	let expr: Expr = parser.parse().unwrap();

	assert_eq!(
		expr,
		Add(
			Box::new(Mul(Box::new(Literal(2.0)), Box::new(Literal(4.0)))),
			Box::new(Literal(3.0)),
		)
	);
}

#[test]
fn order_mul_unary() {
	let mut interface: Interface = Interface::new();

	let equation: &str = "-3 * 2";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new(tokens);
	let expr: Expr = parser.parse().unwrap();

	assert_eq!(
		expr,
		Mul(
			Box::new(Unary(Box::new(Literal(3.0)))),
			Box::new(Literal(2.0))
		)
	);

	let equation: &str = "2 * -3";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new(tokens);
	let expr: Expr = parser.parse().unwrap();

	assert_eq!(
		expr,
		Mul(
			Box::new(Literal(2.0)),
			Box::new(Unary(Box::new(Literal(3.0)))),
		),
	);
}

#[test]
fn order_unary_exponent() {
	let mut interface: Interface = Interface::new();

	let equation: &str = "-3 ^ 2";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new(tokens);
	let expr: Expr = parser.parse().unwrap();

	assert_eq!(
		expr,
		Unary(Box::new(Power(
			Box::new(Literal(3.0)),
			Box::new(Literal(2.0))
		)))
	);

	let equation: &str = "3 ^ -2";
	let tokens: Vec<Token> = interface.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new(tokens);
	let expr: Expr = parser.parse().unwrap();

	assert_eq!(
		expr,
		Power(
			Box::new(Literal(3.0)),
			Box::new(Unary(Box::new(Literal(2.0)))),
		),
	);
}
