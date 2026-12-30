#![allow(non_snake_case)]

mod function;
mod interpreter;
mod lexer;
mod parser;
mod settings;

pub use crate::interpreter::Expr;
pub use crate::lexer::Token;
pub use crate::settings::{
	AngleUnit, CONFIG, OutputType, delete_eviroment, get_saved_settings, load_enviroment,
	save_settings,
};

use function::Function;
use interpreter::parse_indentifier;
use lexer::Lexer;
use parser::Parser;
use std::fmt::Display;

#[derive(Debug, PartialEq)]
#[must_use]
pub enum Error {
	UnexpectedChar(char),
	MultipleDecimalPlaces,
	Unfinshed,
	UnexpectedExpr(Expr),
	UnmatchedBracket,
	UnunifiedEquation,
	MissingToken(Token),
	ExpectedMoreTokens,
	MissingExpression,
	UnexpectedToken(Token),
	UnvaiableOperatorDoubleUp(Token, Token),
	UndefinedBase,
	SyntaxError,
	UnexpectedIdentifier(Token),
	WrongNumberOfParams(usize, usize),
	IncompleteExpression(Token),
}

impl Display for Error {
	fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Error::UnexpectedChar(value) => {
				write!(fmt, "Syntax Error: unexpected character found: {value}")
			},
			Error::MultipleDecimalPlaces => {
				write!(fmt, "Syntax Error: multiple decimal places found")
			},
			Error::Unfinshed => write!(fmt, "Unfinshed"),
			Error::UnexpectedExpr(expr) => write!(fmt, "Unexpected Expression: {expr:?}"),
			Error::UnmatchedBracket => write!(fmt, "Unmatched Bracket"),
			Error::UnunifiedEquation => write!(fmt, "Syntax Error: found more than one equation"),
			Error::MissingToken(expected) => write!(
				fmt,
				"Syntax Error: was looking for {expected:?}, and could not find it"
			),
			Error::ExpectedMoreTokens => write!(fmt, "Expected more Tokens, and none were found"),
			Error::MissingExpression => write!(
				fmt,
				"Expression was unable to be found when one was expected"
			),
			Error::UnexpectedToken(token) => write!(
				fmt,
				"Syntax Error: an unexpected token, {token:?} was found"
			),
			Error::UnvaiableOperatorDoubleUp(op1, op2) => write!(
				fmt,
				"SyntaxError: found {op1:?} and {op2:?} together, they are incompatable"
			),
			Error::UndefinedBase => {
				write!(fmt, "Syntax Error: Base for `Root` or `Log` is missing")
			},
			Error::SyntaxError => write!(fmt, "Syntax Error"),
			Error::UnexpectedIdentifier(ident) => write!(fmt, "{ident:?} is not defined in scope"),
			Error::WrongNumberOfParams(expected, found) => {
				write!(fmt, "Expected {expected} parameters, found {found}")
			},
			Error::IncompleteExpression(token) => write!(
				fmt,
				"Syntax Error: Trying to pass an expression, but instead found {token:?} that did
				not match any expression patterns"
			),
		}
	}
}

#[derive(Debug, Clone)]
pub struct Interface<'a> {
	functions: Vec<Function>,
	variables: Vec<(String, Expr)>,
	current: bool,
	lexer: Lexer<'a>,
	parser: Parser,
}

impl<'a> Interface<'a> {
	pub fn new() -> Self {
		get_saved_settings();
		Interface {
			functions: Vec::new(),
			variables: Vec::new(),
			current: false,
			lexer: Lexer::new(&[]),
			parser: Parser::new(),
		}
	}

	pub fn interpret(&'a mut self, equation: &str) -> Result<Expr, Error> {
		let expr = self.parse(equation)?;
		Expr::reduce(expr)
	}

	pub fn parse(&'a mut self, equation: &str) -> Result<Expr, Error> {
		if !self.current {
			self.lexer.functions = self.functions.as_slice();
			self.current = true;
		}
		self.parser.parse(self.lexer.tokenise(equation)?)
	}

	pub fn tokenise(&'a mut self, equation: &str) -> Result<Vec<lexer::Token>, Error> {
		if !self.current {
			self.lexer.functions = self.functions.as_slice();
			self.current = true;
		}
		return self.lexer.tokenise(equation);
	}

	pub fn add_function(&mut self, name: &str, params: Vec<char>, equation: Expr) {
		let name: (char, Option<usize>) = parse_indentifier(&name);
		self.current = false;
		self.functions.push(Function {
			name,
			params,
			equation,
		});
	}

	pub fn get_functions(&self) -> &Vec<Function> {
		&self.functions
	}

	pub fn remove_function(&mut self, name: &str) {
		let name: (char, Option<usize>) = parse_indentifier(&name);
		for i in 0..self.functions.len() {
			if self.functions[i].name == name {
				self.functions.remove(i);
				self.current = false;
				return;
			}
		}
	}

	pub fn add_variable(&mut self, name: String, expr: Expr) {
		self.variables.push((name, expr));
		self.current = false;
	}

	pub fn get_variables(&self) -> &Vec<(String, Expr)> {
		&self.variables.as_ref()
	}

	pub fn save_enviroment(&self, name: &str) {
		settings::save_enviroment(name, self.clone());
	}
}
