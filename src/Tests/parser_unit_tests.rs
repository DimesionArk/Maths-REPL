use super::Expr::{self, *};
use super::{Error, Function, Parser};
use crate::Token;
use crate::lexer::Lexer;

#[test]
fn independents_test() {
	let functions: &[Function; 1] = &[Function {
		name: String::from("f"),
		params: vec![String::from("a")],
		equation: ImaginaryNumber,
	}];

	let items: Vec<&str> = vec!["f(2)", "1", "a", "Pi", "e", "i", "(1)", "-4"];
	let mut values: Vec<Expr> = Vec::new();
	for item in items {
		let tokens: Vec<Token> = Lexer::new(functions).tokenise(item).unwrap();
		let mut parser: Parser = Parser::new();
		parser.tokens = tokens;
		let expr: Expr = parser.parse_independent().unwrap();
		values.push(expr);
	}

	assert_eq!(
		values,
		vec![
			FuncCall(Box::new(functions[0].clone()), vec![Literal(2, 0)],),
			Literal(1, 0),
			VarRef(String::from("a")),
			Pi,
			EulersNumber,
			ImaginaryNumber,
			Primary(Box::new(Literal(1, 0))),
			Unary(Box::new(Literal(4, 0)))
		]
	);
}

#[test]
fn term_test() {
	let mut lexer = Lexer::new(&[]);

	let equation: &str = "3 + 2";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3, 0)],
		local: 1,
	};

	let expr: Expr = parser.parse_term_rhs().unwrap();

	assert_eq!(expr, Add(Box::new(Literal(3, 0)), Box::new(Literal(2, 0))));

	let equation: &str = "3 - 2";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3, 0)],
		local: 1,
	};

	let expr: Expr = parser.parse_term_rhs().unwrap();

	assert_eq!(expr, Sub(Box::new(Literal(3, 0)), Box::new(Literal(2, 0))));
}

#[test]
fn term_simplify() {
	let mut lexer = Lexer::new(&[]);

	let equation: &str = "3 + - 4";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new();
	let expr: Expr = parser.parse(tokens).unwrap();

	assert_eq!(expr, Sub(Box::new(Literal(3, 0)), Box::new(Literal(4, 0))),);

	let equation: &str = "3 - + 4";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3, 0)],
		local: 1,
	};
	let expr: Expr = parser.parse_term_rhs().unwrap();

	assert_eq!(expr, Sub(Box::new(Literal(3, 0)), Box::new(Literal(4, 0))),);

	let equation: &str = "3 - - 4";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3, 0)],
		local: 1,
	};
	let expr: Expr = parser.parse_term_rhs().unwrap();

	assert_eq!(expr, Add(Box::new(Literal(3, 0)), Box::new(Literal(4, 0))));

	let equation: &str = "3 + + 4";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();
	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3, 0)],
		local: 1,
	};
	let expr: Expr = parser.parse_term_rhs().unwrap();

	assert_eq!(expr, Add(Box::new(Literal(3, 0)), Box::new(Literal(4, 0))));
}

#[test]
fn factor_test() {
	let mut lexer = Lexer::new(&[]);

	let equation: &str = "3 * 2";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3, 0)],
		local: 1,
	};

	let expr: Expr = parser.parse_factor_rhs().unwrap();

	assert_eq!(expr, Mul(Box::new(Literal(3, 0)), Box::new(Literal(2, 0))));

	let equation: &str = "3 / 2";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3, 0)],
		local: 1,
	};

	let expr: Expr = parser.parse_factor_rhs().unwrap();

	assert_eq!(expr, Div(Box::new(Literal(3, 0)), Box::new(Literal(2, 0))));
}

#[test]
fn mul_shorthand() {
	let mut lexer = Lexer::new(&[]);

	let equation: &str = "3(1)";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();
	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3, 0)],
		local: 1,
	};

	let expr: Expr = parser.parse_factor_rhs().unwrap();

	assert_eq!(
		expr,
		Mul(
			Box::new(Literal(3, 0)),
			Box::new(Primary(Box::new(Literal(1, 0))))
		)
	);

	let equation: &str = "3sin(Pi)";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3, 0)],
		local: 1,
	};

	let expr: Expr = parser.parse_factor_rhs().unwrap();

	assert_eq!(
		expr,
		Mul(Box::new(Literal(3, 0)), Box::new(Sine(Box::new(Pi))))
	);
}

#[test]
fn exponent_test() {
	let equation: &str = "3 ^ 2";
	let tokens: Vec<Token> = Lexer::new(&[]).tokenise(equation).unwrap();

	let mut parser: Parser = Parser {
		tokens,
		exprs: vec![Literal(3, 0)],
		local: 1,
	};

	let expr: Expr = parser.parse_exponent_rhs().unwrap();

	assert_eq!(
		expr,
		Power(Box::new(Literal(3, 0)), Box::new(Literal(2, 0)))
	);
}

#[test]
fn primary_test() {
	let equation: &str = "(3)";
	let tokens: Vec<Token> = Lexer::new(&[]).tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new();
	parser.tokens = tokens;
	let expr: Expr = parser.parse_primary().unwrap();

	assert_eq!(expr, Primary(Box::new(Literal(3, 0)),),);
}

#[test]
fn alt_mul_shorthand() {
	let mut lexer = Lexer::new(&[]);

	let equation: &str = "(3)3";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new();
	parser.tokens = tokens;
	let expr: Expr = parser.parse_primary().unwrap();

	assert_eq!(
		expr,
		Mul(
			Box::new(Primary(Box::new(Literal(3, 0)))),
			Box::new(Literal(3, 0))
		)
	);

	let equation: &str = "sqrt(4)2";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut paser: Parser = Parser::new();
	// for some reason calling `parse_fuction` means no tokens are present,
	// thus I have called `parse` to achieve the same result
	let expr: Expr = paser.parse(tokens).unwrap();

	assert_eq!(
		expr,
		Mul(
			Box::new(Root(Box::new(Literal(2, 0)), Box::new(Literal(4, 0)))),
			Box::new(Literal(2, 0)),
		),
	);
}

#[test]
fn predefined_func_test() {
	let equation: &str = "sin(cos(tan(arcsin(arccos(arctan(log{2}(ln(abs(rt{2}(sqrt(4)))))))))))";
	let mut parser: Parser = Parser::new();
	parser.tokens = Lexer::new(&[]).tokenise(equation).unwrap();
	let expr: Expr = parser.parse_function().unwrap();

	assert_eq!(
		expr,
		Sine(Box::new(Cosine(Box::new(Tangent(Box::new(ArcSine(
			Box::new(ArcCosine(Box::new(ArcTangent(Box::new(Log(
				Box::new(Literal(2, 0)),
				Box::new(Log(
					Box::new(EulersNumber),
					Box::new(Abs(Box::new(Root(
						Box::new(Literal(2, 0)),
						Box::new(Root(Box::new(Literal(2, 0)), Box::new(Literal(4, 0))))
					))))
				))
			))))))
		)))))))
	);
}

#[test]
fn order_add_mul() {
	let mut lexer = Lexer::new(&[]);

	let equation: &str = "3 + 2 * 4";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new();
	let expr: Expr = parser.parse(tokens).unwrap();

	assert_eq!(
		expr,
		Add(
			Box::new(Literal(3, 0)),
			Box::new(Mul(Box::new(Literal(2, 0)), Box::new(Literal(4, 0)))),
		)
	);

	let equation: &str = "2 * 4 + 3";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new();
	let expr: Expr = parser.parse(tokens).unwrap();

	assert_eq!(
		expr,
		Add(
			Box::new(Mul(Box::new(Literal(2, 0)), Box::new(Literal(4, 0)))),
			Box::new(Literal(3, 0)),
		)
	);
}

#[test]
fn order_mul_unary() {
	let mut lexer = Lexer::new(&[]);

	let equation: &str = "-3 * 2";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new();
	let expr: Expr = parser.parse(tokens).unwrap();

	assert_eq!(
		expr,
		Mul(
			Box::new(Unary(Box::new(Literal(3, 0)))),
			Box::new(Literal(2, 0))
		)
	);

	let equation: &str = "2 * -3";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new();
	let expr: Expr = parser.parse(tokens).unwrap();

	assert_eq!(
		expr,
		Mul(
			Box::new(Literal(2, 0)),
			Box::new(Unary(Box::new(Literal(3, 0)))),
		),
	);
}

#[test]
fn order_unary_exponent() {
	let mut lexer = Lexer::new(&[]);

	let equation: &str = "-3 ^ 2";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new();
	let expr: Expr = parser.parse(tokens).unwrap();

	assert_eq!(
		expr,
		Unary(Box::new(Power(
			Box::new(Literal(3, 0)),
			Box::new(Literal(2, 0))
		)))
	);

	let equation: &str = "3 ^ -2";
	let tokens: Vec<Token> = lexer.tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new();
	let expr: Expr = parser.parse(tokens).unwrap();

	assert_eq!(
		expr,
		Power(
			Box::new(Literal(3, 0)),
			Box::new(Unary(Box::new(Literal(2, 0)))),
		),
	);
}

#[test]
fn order_add_funcref() {
	let functions: &[Function; 1] = &[Function {
		name: "f".to_string(),
		params: vec!["x".to_string()],
		equation: ImaginaryNumber,
	}];

	let equation: &str = "1+f(2)";
	let tokens: Vec<Token> = Lexer::new(functions).tokenise(equation).unwrap();

	let mut parser: Parser = Parser::new();
	let expr: Expr = parser.parse(tokens).unwrap();

	assert_eq!(
		expr,
		Add(
			Box::new(Literal(1, 0)),
			Box::new(FuncCall(
				Box::new(functions[0].clone()),
				vec![Literal(2, 0)]
			))
		)
	);
}

#[test]
fn parse_independent_errors() {
	let mut parser: Parser = Parser::new();
	let error: Error = parser.parse_independent().unwrap_err();

	assert_eq!(error, Error::ExpectedMoreTokens);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Div];
	let error: Error = parser.parse_independent().unwrap_err();

	assert_eq!(error, Error::UnexpectedToken(Token::Div));
}

#[test]
fn parse_rhs_errors() {
	let mut parser: Parser = Parser::new();
	let error: Error = parser.parse_rhs().unwrap_err();

	assert_eq!(error, Error::ExpectedMoreTokens);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Literal(2, 0)];
	let error: Error = parser.parse_rhs().unwrap_err();

	assert_eq!(error, Error::UnexpectedToken(Token::Literal(2, 0)));
}

#[test]
fn parse_term_rhs_errors() {
	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Add];
	let error: Error = parser.parse_term_rhs().unwrap_err();

	assert_eq!(error, Error::ExpectedMoreTokens);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Add, Token::Mul];
	let error: Error = parser.parse_term_rhs().unwrap_err();

	assert_eq!(
		error,
		Error::UnvaiableOperatorDoubleUp(Token::Add, Token::Mul)
	);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Add, Token::RBrace];
	let error: Error = parser.parse_term_rhs().unwrap_err();

	assert_eq!(error, Error::IncompleteExpression(Token::RBrace));
}

#[test]
fn parse_factor_rhs_errors() {
	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Mul];
	let error: Error = parser.parse_factor_rhs().unwrap_err();

	assert_eq!(error, Error::ExpectedMoreTokens);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Mul, Token::Add];
	let error: Error = parser.parse_factor_rhs().unwrap_err();

	assert_eq!(
		error,
		Error::UnvaiableOperatorDoubleUp(Token::Mul, Token::Add)
	);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Mul, Token::RBrace];
	let error: Error = parser.parse_factor_rhs().unwrap_err();

	assert_eq!(error, Error::IncompleteExpression(Token::RBrace));

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Literal(2, 0)];
	parser.exprs.push(Literal(7, 0));
	let error: Error = parser.parse_factor_rhs().unwrap_err();

	assert_eq!(error, Error::UnunifiedEquation);
}

#[test]
fn parse_unary_errors() {
	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Mul];
	let error: Error = parser.parse_unary().unwrap_err();

	assert_eq!(error, Error::ExpectedMoreTokens);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Sub, Token::Add];
	let error: Error = parser.parse_unary().unwrap_err();

	assert_eq!(
		error,
		Error::UnvaiableOperatorDoubleUp(Token::Sub, Token::Add)
	)
}

#[test]
fn parse_exponent_rhs_errors() {
	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Exponent];
	let error: Error = parser.parse_exponent_rhs().unwrap_err();

	assert_eq!(error, Error::ExpectedMoreTokens);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Exponent, Token::Add];
	let error: Error = parser.parse_exponent_rhs().unwrap_err();

	assert_eq!(
		error,
		Error::UnvaiableOperatorDoubleUp(Token::Exponent, Token::Add)
	);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Exponent, Token::RBrace];
	let error: Error = parser.parse_exponent_rhs().unwrap_err();

	assert_eq!(error, Error::IncompleteExpression(Token::RBrace));
}

#[test]
fn parse_function_errors() {
	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Logarithm];
	let error: Error = parser.parse_function().unwrap_err();

	assert_eq!(error, Error::MissingToken(Token::LCurlyBrace));

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Logarithm, Token::LCurlyBrace, Token::RCurlyBrace];
	let error: Error = parser.parse_function().unwrap_err();

	assert_eq!(error, Error::UndefinedBase);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Logarithm, Token::LCurlyBrace, Token::Literal(2, 0)];
	let error: Error = parser.parse_function().unwrap_err();

	assert_eq!(error, Error::MissingToken(Token::RBrace));

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Sine];
	let error: Error = parser.parse_function().unwrap_err();

	assert_eq!(error, Error::MissingToken(Token::LBrace));

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Sine, Token::LBrace, Token::RBrace];
	let error: Error = parser.parse_function().unwrap_err();

	assert_eq!(error, Error::MissingExpression);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Sine, Token::LBrace, Token::Literal(2, 0)];
	let error: Error = parser.parse_function().unwrap_err();

	assert_eq!(error, Error::MissingToken(Token::RBrace));
}

#[test]
fn parse_custom_function_errors() {
	let func: Function = Function {
		name: "f".to_string(),
		params: vec!["x".to_string()],
		equation: Expr::ImaginaryNumber,
	};

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Comma];
	let error: Error = parser.parse_custom_function(func.clone()).unwrap_err();

	assert_eq!(error, Error::MissingExpression);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::RBrace];
	let error: Error = parser.parse_custom_function(func.clone()).unwrap_err();

	assert_eq!(error, Error::MissingExpression);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Literal(2, 0)];
	let error: Error = parser.parse_custom_function(func).unwrap_err();

	assert_eq!(error, Error::MissingToken(Token::RBrace));

	let func: Function = Function {
		name: "f".to_string(),
		params: vec!["x".to_string(), "y".to_string()],
		equation: Expr::ImaginaryNumber,
	};

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Literal(2, 0)];
	let error: Error = parser.parse_custom_function(func.clone()).unwrap_err();

	assert_eq!(error, Error::MissingExpression);

	// Second loop checks

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Literal(2, 0), Token::Comma, Token::RBrace];
	let error: Error = parser.parse_custom_function(func.clone()).unwrap_err();

	assert_eq!(error, Error::MissingExpression);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Literal(2, 0), Token::Comma, Token::Comma];
	let error: Error = parser.parse_custom_function(func.clone()).unwrap_err();

	assert_eq!(error, Error::MissingExpression);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Literal(2, 0), Token::Comma, Token::Literal(2, 0)];
	let error: Error = parser.parse_custom_function(func.clone()).unwrap_err();

	assert_eq!(error, Error::MissingToken(Token::RBrace));

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::Literal(2, 0), Token::RBrace];
	let error: Error = parser.parse_custom_function(func).unwrap_err();

	assert_eq!(error, Error::WrongNumberOfParams(2, 1));
}

#[test]
fn parse_primary_errors() {
	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::LBrace, Token::RBrace];
	let error: Error = parser.parse_primary().unwrap_err();

	assert_eq!(error, Error::MissingExpression);

	let mut parser: Parser = Parser::new();
	parser.tokens = vec![Token::LBrace, Token::Literal(2, 0)];
	let error: Error = parser.parse_primary().unwrap_err();

	assert_eq![error, Error::MissingToken(Token::RBrace)];
}

#[test]
fn incomplete_expr_functions() {
	let functions: &[Function; 1] = &[Function {
		name: String::from("f"),
		params: vec![String::from("a")],
		equation: ImaginaryNumber,
	}];
	let mut lexer = Lexer::new(functions);
	let mut parser = Parser::new();

	let equation: &str = "f(1 +)";
	let error: Error = parser.parse(lexer.tokenise(equation).unwrap()).unwrap_err();

	assert_eq!(error, Error::IncompleteExpression(Token::RBrace));

	let equation: &str = "f(1 *)";
	let error: Error = parser.parse(lexer.tokenise(equation).unwrap()).unwrap_err();

	assert_eq!(error, Error::IncompleteExpression(Token::RBrace));

	let equation: &str = "f(1 ^)";
	let error: Error = parser.parse(lexer.tokenise(equation).unwrap()).unwrap_err();

	assert_eq!(error, Error::IncompleteExpression(Token::RBrace));
}
