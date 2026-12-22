//! # Parser
//!
//! 'parser' is a module to be used after the lexer has tokenised an eqution,
//! to turn the unorded tokens into a structured expression tree, which can then be evaluated.
//!
//! The parser is designed to be used with the `Interface` struct, which handles the
//! lexing and parsing of equations, as well as the storage of values
//! given to variables and custom functions.
//!
//!
//! # Errors
//!
//!
//! # Grammar
//!
//! ```no_test
//! Expr -> Term
//! Term -> Factor ['+','-'] Term | Factor
//! Factor -> Unary ['*', '/'] Factor| Value Function | Unary
//! Unary -> '-' Unary | Exponent
//! Exponent -> Function '^' Exponent | Function
//! Function -> FuncRef '(' Term ')' | "rt" Term '(' Term ')' | '(' Term ')' | Value
//! Value -> Literal | VarRef | Constant
//! ```
//!
//! # Example
//!
//! ```no_test
//! # use maths_REPL::{Expr, Interface, Token};
//!
//! let mut interface: Interface = Interface::new();
//! let equation: &str = "3 + 2 * 4";
//! let tokens: Vec<Token> = interface.tokenise(equation).unwrap();
//!
//! let mut parser: Parser = Parser::new(tokens);
//! let expr: Expr = parser.parse().unwrap();
//!
//! assert_eq!(
//! 	expr,
//! 	Expr::Add(
//! 		Box::new(Expr::Literal(3.0)),
//! 		Box::new(Expr::Mul(
//! 			Box::new(Expr::Literal(2.0)),
//! 			Box::new(Expr::Literal(4.0))
//! 		))
//! 	)
//! );
//! ```

#[cfg(test)]
#[path = "Tests/parser_unit_tests.rs"]
mod parser_unit_tests;

use super::{Error, Function, Token};

use serde::{Deserialize, Serialize};

/// The `Expr` enum represents the different types of expressions that can be parsed from a mathematical equation.
/// Each variant corresponds to a specific mathematical operation or value, allowing for the construction of an
/// Asynchronous Expression Tree (AST) evaluated later to give a result.
///
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expr {
	Add(Box<Self>, Box<Self>),
	Sub(Box<Self>, Box<Self>),
	Mul(Box<Self>, Box<Self>),
	Div(Box<Self>, Box<Self>),
	Unary(Box<Self>),
	Power(Box<Self>, Box<Self>),
	Root(Box<Self>, Box<Self>),
	Sine(Box<Self>),
	Cosine(Box<Self>),
	Tangent(Box<Self>),
	ArcSine(Box<Self>),
	ArcCosine(Box<Self>),
	ArcTangent(Box<Self>),
	Log(Box<Self>, Box<Self>),
	Abs(Box<Self>),
	Factorial(Box<Expr>),
	FuncCall(String, Vec<Expr>),
	Primary(Box<Self>),
	Literal(f64),
	VarRef(String),
	EulersNumber,
	Pi,
	ImaginaryNumber,
	Equals(Box<Expr>, Box<Expr>),
	GreaterThan(Box<Expr>, Box<Expr>),
	LessThan(Box<Expr>, Box<Expr>),
}

/// The `parser` Struct is the main struct of the parser module; used to parse
/// a vector of tokens into an expression tree.
///
/// This struct takes a vector of tokens, from this the AST is built by going
/// through each token and using the gammar rules defined in the module
/// documentation to build a tree that follows Order of Operations.
///   
#[derive(Debug, Clone)]
pub(crate) struct Parser {
	tokens: Vec<Token>,
	exprs: Vec<Expr>,
	local: usize,
}

impl Parser {
	pub fn new(tokens: Vec<Token>) -> Self {
		Parser {
			tokens,
			exprs: Vec::new(),
			local: 0,
		}
	}

	/// the `parse()` method is what should be used when starting the parse.
	/// This method will build and return the correct expression if vailid.
	///
	/// [-] # Workings
	/// Calls the `_parse()` method to build the AST from the tokens
	///	vector, and then checks if there are any tokens left over that have
	/// not beem looked over; if there are that means the equation has
	/// incorrect syntax.
	///
	/// # Example
	/// ```no_test
	/// # use maths_REPL{Expr, Interface, Token};
	/// let mut interface: Interface = Interface::new();
	/// let equation: &str = "3 + 2 * 4";
	/// let tokens: Vec<Token> = interface.tokenise(equation).unwrap();
	///
	/// let mut parser: Parser = Parser::new(tokens);
	/// let expr: Expr = parser.parse().unwrap();
	///
	/// assert_eq!(
	/// 	expr,
	/// 	Expr::Add(
	/// 		Box::new(Expr::Literal(3.0)),
	/// 		Box::new(Expr::Mul(
	/// 			Box::new(Expr::Literal(2.0)),
	/// 			Box::new(Expr::Literal(4.0))
	/// 		))
	/// 	)
	/// );
	/// ```
	///
	/// # How to use
	/// This method should be used at the start of parsing an equation, it has the
	///	complete set of checks and will return a viable expression if provided
	/// or an error if the equation is invalid.
	///
	/// It is the method exposed for use because of the above reasons.
	///
	/// [-] # Errors
	/// Returns an error if the `_parse()` method does, if the program did not get
	/// through all the tokens it was give, or if the final result is comprised of
	/// multiple expressions.
	///
	/// The last two should only happen in the case of an incorrect vector of
	/// tokens being parsed.
	///
	pub(crate) fn parse(&mut self) -> Result<Expr, Error> {
		let expr: Expr = self._parse()?;

		if self.local < self.tokens.len() {
			return Err(Error::UnunifiedEquation);
		}

		if self.exprs.len() > 0 {
			return Err(Error::UnunifiedEquation);
		}

		Ok(expr)
	}

	/// This method is used to parse the tokens without the final checks; this
	/// is so it can be used by the other methods to parse expressions that
	/// have following tokens.
	///
	/// [-] # Workings
	/// This method first gets to initial expression by calling
	/// `parse_independent()` this will check all the possible base tokens and
	/// return the matching one, then a check if there are any more tokens to
	/// parse, if there the rest of the expression is parsed.
	///
	/// [-] # Extra
	/// It is worth noting that some expressions will have tokens left but
	///	cause `_parse()` to return an error, thus this method will return an
	/// error; the further method circumvent this by expecting a partcular
	/// error and then those senarios always have an expression in `exprs` and
	/// pops that value off the stack.
	///
	/// # How to use
	/// this method is to be used when parsing an expression that has following
	/// tokens. It is also used by the `parse()` method as it is the way to
	/// parse an expression, and the `parse()` method just adds final checks to
	/// confirm the validity of the expression.
	///
	/// [-] # Errors
	/// An error will only occurr in other parts of the program, and only those
	/// will cause this method to return an error.
	///
	fn _parse(&mut self) -> Result<Expr, Error> {
		let initial: Expr = self.parse_independent()?;
		if let None = self.peek() {
			return Ok(initial);
		};

		self.exprs.push(initial);
		self.parse_rhs()
	}

	/// Used to parse the initial tokens of an expression. This method matches
	/// all possible tokens that could appear at the start of an expression.
	///
	/// [-] # Workings
	/// First the value of the next token is pulled (if it is `None` then an
	/// error is returned), after this the token is matched against possible
	/// options it could be, if one matches then the token is parsed along with
	/// any other tokens that are part of the expression. In the case of a none
	/// of the tokens matching then a check is preformed to determine if the
	/// token is a function call, if so a function expression is parsed, if not
	/// then an error is returned stating an unexpected token was found.
	///
	/// [-] # Extra
	/// It is worth noting that this method could be called by the program when
	/// an error is intentional in the syntax of a statment, it will return an
	/// error but in these cases the error is handled and an expression is
	/// always on the stack to be popped off the stack and used.
	///
	/// # How to use
	/// Use this method to parse the initial tokens of an expression. This
	/// means it should be used when a value is being look for; for instance
	/// when a term is parsed this method will be called to find the lhs value
	/// and the right rhs value.
	///
	/// [-] # Errors
	/// Returns an error if: no tokens are found when called; this could occur
	/// if "1 +" was being parsed. Or if an unexpected token is found on
	/// inspection.
	///
	fn parse_independent(&mut self) -> Result<Expr, Error> {
		let Some(token) = self.peek() else {
			return Err(Error::ExpectedMoreTokens);
		};

		let expr: Expr = match token {
			Token::Literal(value) => Expr::Literal(*value),
			Token::VarRef(value) => Expr::VarRef(value.clone()),
			Token::Pi => Expr::Pi,
			Token::EulersNumber => Expr::EulersNumber,
			Token::ImaginaryNumber => Expr::ImaginaryNumber,
			Token::LBrace => return self.parse_primary(),
			Token::Sub => return self.parse_unary(),
			_ => {
				if token.is_a_fuction() {
					return self.parse_function();
				}
				return Err(Error::UnexpectedToken(token.clone()));
			},
		};

		self.local += 1;
		if let Some(Token::Factorial) = self.peek() {
			return Ok(Expr::Factorial(Box::new(expr)));
		}
		Ok(expr)
	}

	fn parse_rhs(&mut self) -> Result<Expr, Error> {
		let Some(next) = self.peek() else {
			return Err(Error::ExpectedMoreTokens);
		};

		match next {
			Token::Add | Token::Sub => self.parse_term_rhs(),
			Token::Mul
			| Token::Div
			| Token::LBrace
			| Token::VarRef(_)
			| Token::EulersNumber
			| Token::ImaginaryNumber
			| Token::Pi => self.parse_factor_rhs(),
			Token::Exponent => self.parse_exponent_rhs(),
			Token::Equals | Token::GreaterThan | Token::LessThan => self.parse_comparason(),
			_ => {
				if next.is_a_fuction() {
					return self.parse_rhs();
				}
				return Err(Error::UnexpectedToken(next.clone()));
			},
		}
	}

	fn parse_term_rhs(&mut self) -> Result<Expr, Error> {
		let mut operator_token: Token;
		// Only called when the next token is a + or -
		unsafe {
			operator_token = self.next_token().unwrap_unchecked().clone();
		}

		loop {
			let Some(next) = self.peek() else {
				return Err(Error::ExpectedMoreTokens);
			};

			match *next {
				Token::Add => (),
				Token::Sub => {
					operator_token = match operator_token {
						Token::Add => Token::Sub,
						Token::Sub => Token::Add,
						_ => unreachable!(),
					};
				},
				Token::Mul | Token::Div | Token::Exponent => {
					return Err(Error::UnvaiableOperatorDoubleUp(
						operator_token,
						next.clone(),
					));
				},
				_ => break,
			}
			self.local += 1;
		}

		let mut rhs: Expr;
		match self.parse_independent() {
			Ok(expr) => rhs = expr,
			Err(Error::UnexpectedToken(token)) => return Err(Error::IncompleteExpression(token)),
			Err(error) => return Err(error),
		}

		let mut continued: bool = false;
		if let Some(next) = self.peek() {
			match next {
				Token::Add | Token::Sub | Token::Comma | Token::RBrace => {
					continued = true;
				},
				_ => {
					self.exprs.push(rhs);
					rhs = self.parse_rhs()?;
				},
			};
		}

		let lhs: Expr;
		// function called only when there is an expression on the stack
		unsafe {
			lhs = self.exprs.pop().unwrap_unchecked();
		}
		let expr: Expr = match operator_token {
			Token::Add => Expr::Add(Box::new(lhs), Box::new(rhs)),
			Token::Sub => Expr::Sub(Box::new(lhs), Box::new(rhs)),
			_ => unreachable!(),
		};

		if continued {
			self.exprs.push(expr);
			return self.parse_rhs();
		}
		Ok(expr)
	}

	fn parse_factor_rhs(&mut self) -> Result<Expr, Error> {
		let operator_token: Token;
		// Only called when there is the token `Mul`, `Div`, `LBrace`, `Root`, `VarRef` a constant or a function is next
		unsafe {
			operator_token = self.peek().unwrap_unchecked().clone();
		}

		if let Token::Mul | Token::Div = operator_token {
			self.local += 1;
		}

		let Some(next) = self.peek() else {
			return Err(Error::ExpectedMoreTokens);
		};

		if let Token::Add | Token::Mul | Token::Div | Token::Exponent = next {
			return Err(Error::UnvaiableOperatorDoubleUp(
				operator_token,
				next.clone(),
			));
		}

		let mut rhs: Expr;
		match self.parse_independent() {
			Ok(expr) => rhs = expr,
			Err(Error::UnexpectedToken(token)) => return Err(Error::IncompleteExpression(token)),
			Err(error) => return Err(error),
		};

		let mut continued: bool = false;
		if let Some(next) = self.peek() {
			match next {
				Token::Add
				| Token::Sub
				| Token::Mul
				| Token::Div
				| Token::Comma
				| Token::LBrace
				| Token::RBrace
				| Token::VarRef(_)
				| Token::EulersNumber
				| Token::ImaginaryNumber
				| Token::Pi => {
					continued = true;
				},
				_ => {
					if next.is_a_fuction() {
						continued = true;
					} else {
						self.exprs.push(rhs);
						rhs = self.parse_rhs()?;
					}
				},
			};
		}

		let lhs: Expr;
		// function called only when there is an expression on the stack
		unsafe {
			lhs = self.exprs.pop().unwrap_unchecked();
		};
		let expr: Expr = match operator_token {
			Token::Mul | Token::LBrace | Token::VarRef(_) => {
				Expr::Mul(Box::new(lhs), Box::new(rhs))
			},
			Token::Div => Expr::Div(Box::new(lhs), Box::new(rhs)),
			_ => {
				if operator_token.is_a_fuction() {
					Expr::Mul(Box::new(lhs), Box::new(rhs))
				} else {
					return Err(Error::UnunifiedEquation);
				}
			},
		};

		if continued {
			self.exprs.push(expr);
			return self.parse_rhs();
		}
		Ok(expr)
	}

	fn parse_unary(&mut self) -> Result<Expr, Error> {
		self.local += 1;

		let Some(next) = self.peek() else {
			return Err(Error::ExpectedMoreTokens);
		};

		match next {
			Token::Add | Token::Mul | Token::Div | Token::Exponent => {
				return Err(Error::UnvaiableOperatorDoubleUp(Token::Sub, next.clone()));
			},
			Token::Sub => {
				self.local += 1;
				return Ok(self.parse_independent()?);
			},
			_ => (),
		}

		let mut expr: Expr = self.parse_independent()?;

		if let Some(next) = self.peek() {
			match next {
				Token::Add
				| Token::Sub
				| Token::Mul
				| Token::Div
				| Token::Comma
				| Token::LBrace
				| Token::RBrace => (),
				_ => {
					if !next.is_a_fuction() {
						self.exprs.push(expr);
						expr = self.parse_rhs()?;
					};
				},
			}
		}

		Ok(Expr::Unary(Box::new(expr)))
	}

	fn parse_exponent_rhs(&mut self) -> Result<Expr, Error> {
		// function only called when `Exponent` is the next token
		self.local += 1;

		if let Some(next) = self.peek() {
			if let Token::Add | Token::Mul | Token::Div | Token::Exponent = next {
				return Err(Error::UnvaiableOperatorDoubleUp(
					Token::Exponent,
					next.clone(),
				));
			};
		} else {
			return Err(Error::ExpectedMoreTokens);
		};

		let mut rhs: Expr;
		match self.parse_independent() {
			Ok(expr) => rhs = expr,
			Err(Error::UnexpectedToken(token)) => return Err(Error::IncompleteExpression(token)),
			Err(error) => return Err(error),
		};

		let mut continued: bool = false;
		if let Some(next) = self.peek() {
			if let Token::Add
			| Token::Sub
			| Token::Mul
			| Token::Div
			| Token::Comma
			| Token::LBrace
			| Token::RBrace = next
			{
				continued = true;
			} else if next.is_a_fuction() {
				continued = true;
			} else {
				self.exprs.push(rhs);
				rhs = self.parse_rhs()?
			}
		};

		let lhs: Expr;
		// Function called only after a value has been added to `exprs`
		unsafe {
			lhs = self.exprs.pop().unwrap_unchecked();
		}

		let expr: Expr = Expr::Power(Box::new(lhs), Box::new(rhs));
		if continued {
			self.exprs.push(expr);
			return self.parse_rhs();
		}
		Ok(expr)
	}

	fn parse_function(&mut self) -> Result<Expr, Error> {
		let call: Token;
		// Function only called when a function call takes place
		unsafe {
			call = self.next_token().unwrap_unchecked().clone();
		}

		let mut base: Result<Expr, Error> = Err(Error::UndefinedBase);
		if let Token::Logarithm | Token::Root = call {
			let Some(Token::LCurlyBrace) = self.next_token() else {
				return Err(Error::MissingToken(Token::LCurlyBrace));
			};

			if let Some(Token::RCurlyBrace) = self.peek() {
				return Err(Error::UndefinedBase);
			}

			match self._parse() {
				Err(Error::UnexpectedToken(Token::RCurlyBrace)) => self.local += 1,
				Err(error) => return Err(error),
				Ok(_) => return Err(Error::MissingToken(Token::RBrace)),
			}

			let expr: Expr;
			// Already checked if there was no expression, and if another error
			// occured that error would have been returned, thus an expression
			// must be present.
			unsafe {
				expr = self.exprs.pop().unwrap_unchecked();
			}

			base = Ok(expr);
		}

		let Some(Token::LBrace) = self.next_token() else {
			return Err(Error::MissingToken(Token::LBrace));
		};

		if let Some(Token::RBrace) = self.peek() {
			return Err(Error::MissingExpression);
		}

		if let Token::FuncRef(func) = call {
			return self.parse_custom_function(func);
		}

		// Check already preformed for there being no expression, and if another error
		// occured that error would have been returned, thus an expression
		// must be present.
		let expr: Expr = match self._parse() {
			Err(Error::UnexpectedToken(Token::RBrace)) => unsafe {
				self.exprs.pop().unwrap_unchecked()
			},
			Err(error) => return Err(error),
			Ok(_) => return Err(Error::MissingToken(Token::RBrace)),
		};

		self.local += 1;

		let func: Expr = match call {
			Token::Sine => Expr::Sine(Box::new(expr)),
			Token::Cosine => Expr::Cosine(Box::new(expr)),
			Token::Tangent => Expr::Tangent(Box::new(expr)),
			Token::ArcSine => Expr::ArcSine(Box::new(expr)),
			Token::ArcCosine => Expr::ArcCosine(Box::new(expr)),
			Token::ArcTangent => Expr::ArcTangent(Box::new(expr)),
			Token::AbsoluteValue => Expr::Abs(Box::new(expr)),
			Token::Logarithm => Expr::Log(Box::new(base?), Box::new(expr)),
			Token::NaturalLog => Expr::Log(Box::new(Expr::EulersNumber), Box::new(expr)),
			Token::Root => Expr::Root(Box::new(base?), Box::new(expr)),
			Token::Sqrt => Expr::Root(Box::new(Expr::Literal(2.0)), Box::new(expr)),
			_ => return Err(Error::UnexpectedIdentifier(call.clone())),
		};

		let Some(next) = self.peek() else {
			return Ok(func);
		};

		Ok(match next {
			Token::Literal(_)
			| Token::ImaginaryNumber
			| Token::VarRef(_)
			| Token::Pi
			| Token::EulersNumber => {
				let expr: Expr = self.parse_independent()?;
				Expr::Mul(Box::new(func), Box::new(expr))
			},
			_ => func,
		})
	}

	fn parse_custom_function(&mut self, func: Function) -> Result<Expr, Error> {
		let mut params: Vec<Expr> = Vec::new();
		loop {
			if let Some(Token::Comma | Token::RBrace) = self.peek() {
				return Err(Error::MissingExpression);
			}

			let Err(error) = self._parse() else {
				if func.params.len() - 1 == params.len() {
					return Err(Error::MissingToken(Token::RBrace));
				} else {
					return Err(Error::MissingExpression);
				}
			};

			self.local += 1;
			let expr: Expr;
			// Check for the presence of expression already preformed.
			unsafe {
				expr = self.exprs.pop().unwrap_unchecked();
			};
			params.push(expr);

			match error {
				Error::UnexpectedToken(Token::Comma) => continue,
				Error::UnexpectedToken(Token::RBrace) => break,
				_ => return Err(error),
			}
		}

		if params.len() != func.params.len() {
			return Err(Error::WrongNumberOfParams(func.params.len(), params.len()));
		}

		let func: Expr = Expr::FuncCall(func.name, params);
		let Some(next) = self.next_token() else {
			return Ok(func);
		};

		Ok(match next {
			Token::Literal(_)
			| Token::ImaginaryNumber
			| Token::VarRef(_)
			| Token::Pi
			| Token::EulersNumber => {
				let expr: Expr = self.parse_independent()?;
				Expr::Mul(Box::new(func), Box::new(expr))
			},
			_ => func,
		})
	}

	fn parse_primary(&mut self) -> Result<Expr, Error> {
		let opener: Token;
		unsafe {
			opener = self.next_token().unwrap_unchecked().clone();
		}

		if let Some(Token::RBrace | Token::RSquareBrace) = self.peek() {
			return Err(Error::MissingExpression);
		}

		let closer: Token = match opener {
			Token::LBrace => Token::RBrace,
			Token::LSquareBrace => Token::RSquareBrace,
			_ => unreachable!(),
		};

		match self._parse() {
			Err(Error::UnexpectedToken(token)) => {
				if closer == token {
					self.local += 1;
				} else {
					return Err(Error::UnexpectedToken(token));
				}
			},
			Err(error) => return Err(error),
			Ok(_) => return Err(Error::MissingToken(Token::RBrace)),
		}

		let inside: Expr;
		unsafe {
			inside = self.exprs.pop().unwrap_unchecked();
		}

		let Some(next) = self.peek() else {
			return Ok(Expr::Primary(Box::new(inside)));
		};

		Ok(match next {
			Token::Literal(_)
			| Token::ImaginaryNumber
			| Token::VarRef(_)
			| Token::Pi
			| Token::EulersNumber => {
				let expr: Expr = self.parse_independent()?;
				Expr::Mul(Box::new(Expr::Primary(Box::new(inside))), Box::new(expr))
			},
			_ => inside,
		})
	}

	fn parse_comparason(&mut self) -> Result<Expr, Error> {
		let operator: Token;
		unsafe {
			operator = self.next_token().unwrap_unchecked().clone();
		}
		let rhs: Expr = self._parse()?;
		let lhs: Expr;
		unsafe {
			lhs = self.exprs.pop().unwrap_unchecked();
		}
		Ok(match operator {
			Token::Equals => Expr::Equals(Box::new(lhs), Box::new(rhs)),
			Token::GreaterThan => Expr::GreaterThan(Box::new(lhs), Box::new(rhs)),
			Token::LessThan => Expr::LessThan(Box::new(lhs), Box::new(rhs)),
			_ => unreachable!(),
		})
	}

	#[inline]
	fn next_token(&mut self) -> Option<&Token> {
		if self.local >= self.tokens.len() {
			return None;
		}

		let token: &Token = &self.tokens[self.local];
		self.local += 1;
		Some(token)
	}

	#[inline]
	fn peek(&mut self) -> Option<&Token> {
		if self.local >= self.tokens.len() {
			return None;
		}

		Some(&self.tokens[self.local])
	}
}
