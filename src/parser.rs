//! # Parser
//! 
//! 'parser' is a module to be used after the lexer has tokenised the eqution,
//! so that order can be added.
//! 
//! Anything (touched)
//! # Grammar
//! ```
//! Expr -> Term
//! Term -> Factor ['+','-'] Term | Factor
//! Factor -> Unary ['*', '/'] Factor| Value Function | Unary
//! Unary -> '-' Unary | Exponent
//! Exponent -> Function '^' Exponent | Function
//! Function -> FuncRef '(' Term ')' | "rt" Term '(' Term ')' | '(' Term ')' | Value
//! Value -> Literal | VarRef | Constant
//! ```

use crate::lexer::Token;
use super::{Function, Error};

#[derive(Debug, Clone, PartialEq)]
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
	ASine(Box<Self>),
	ACosine(Box<Self>),
	ATangent(Box<Self>),
	Log(Box<Self>, Box<Self>),
	Abs(Box<Self>),
	FuncCall(String, Vec<Expr>),
	Primary(Box<Self>),
	Literal(f64),
	VarRef(String),
	EulersNumber,
	Pi,
	ImaginaryNumber,
}

#[derive(Debug, Clone)]
pub struct Parser {
    tokens: Vec<Token>,
	exprs: Vec<Expr>,
	local: usize,
}

impl Parser {
	pub fn new(tokens: Vec<Token>) -> Self {
	    Parser { 
			tokens: tokens, 
			exprs: Vec::new(),
			local: 0,
		}
	}

	pub fn parse(&mut self) -> Result<Expr, Error>  {
		let expr: Expr = self.parse_independent()?;
		self.exprs.push(expr);
		while self.local < self.tokens.len() { 
			let expr: Expr = self.parse_rhs()?;
			self.exprs.push(expr);
		}
		if self.exprs.len() == 1 {
			// ^^ Checked it will not be null there
			unsafe {
				Ok(self.exprs.pop().unwrap_unchecked())
			}
		} else {
			return Err(Error::UnunifiedEquation);
		}	
	}

	fn _parse(&mut self) -> Result<Expr, Error> {
		let initial: Expr = self.parse_independent()?;
		if let None = self.peek() {
			return Ok(initial);	
		};

		self.exprs.push(initial);
		self.parse_rhs()
	}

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
			Token::RBrace => {
				self.local -= 1;
				if self.tokens.len() != 1 {
					return Err(Error::UnunifiedEquation);
				}

				let Some(expr) = self.exprs.pop() else {
					return Err(Error::MissingExpression);
				};
				return Ok(expr);
			},
			Token::Sub => self.parse_unary()?,
			_ => { 
				if token.is_a_fuction() {
					return self.parse_function();
				}
				return Err(Error::UnexpectedToken(token.clone()));
			},
		};

		self.local += 1;
		Ok(expr)
	}

	fn parse_rhs(&mut self) -> Result<Expr, Error> {
		let Some(next) = self.peek() else {
			return Err(Error::ExpectedMoreTokens);
		};

		match next {
			Token::Add | Token::Sub => self.parse_term_rhs(),
			Token::Mul | Token::Div | Token::LBrace => self.parse_factor_rhs(),
			Token::Exponent => self.parse_exponent_rhs(),
			_ => {
				if next.is_a_fuction() {
					return self.parse_term_rhs()
				}
				return Err(Error::UnexpectedToken(next.clone()));
			}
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
				return Err(Error::ExpectedMoreTokens
);
			};
			
			if *next == Token::Add{
				self.local += 1;
				continue;
			} else if *next == Token::Sub {
				self.local += 1;
				operator_token = match operator_token {
					Token::Add => Token::Sub,
					Token::Sub => Token::Add,
					_ => unreachable!(),
				};
			} else if let Token::Mul | Token::Sub | Token::Exponent = next {
				return Err(Error::UnvaiableOperatorDoubleUp(operator_token, next.clone()));
			} else {
				break;
			}
		}

		let expr: Expr = self.parse_independent()?;

		let continued: bool;
		let rhs: Expr;
		if let Some(next) = self.peek() {
			rhs = match next {
				Token::Add | Token::Sub => {
					continued = true;
					expr
				}
				_ => {
					continued = false;
					self.exprs.push(expr);
					self.parse_rhs()?
				},
			};	
		} else {
			continued = false;
			rhs = expr;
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
			return self.parse_term_rhs();
		}
		Ok(expr)
	}

	fn parse_factor_rhs(&mut self) -> Result<Expr, Error> {
		let operator_token: Token;
		// Only called when there is the token `Mul`, `Div`, `LBrace`, `Root`, or a function is next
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
			return Err(Error::UnvaiableOperatorDoubleUp(operator_token, next.clone()));
		}

		let expr: Expr = self.parse_independent()?;
		
		let mut  continued: bool = false;
		let rhs: Expr;
		if let Some(next) = self.peek() {
			rhs = match next {
				Token::Add | Token::Sub | Token::Mul | Token::Div | Token::LBrace => {
					continued = true;
					expr
				}
				_ => {
					if next.is_a_fuction() {
						expr
					} else {
						self.exprs.push(expr);
						self.parse_rhs()?
					}
				},
			};
		} else {
			rhs = expr;
		};
		

		let lhs: Expr;
		// function called only when there is an expression on the stack
		unsafe {
			lhs = self.exprs.pop().unwrap_unchecked();
		};
		let expr: Expr = match operator_token {
			Token::Mul | Token::RBrace => Expr::Mul(Box::new(lhs), Box::new(rhs)),
			Token::Sub => Expr::Sub(Box::new(lhs), Box::new(rhs)),
			_ => {
				if operator_token.is_a_fuction() {
					Expr::Mul(Box::new(lhs), Box::new(rhs))
				} else {
					return Err(Error::UnunifiedEquation)
				}
			}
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

		if let Token::Add | Token::Mul | Token::Div | Token::Exponent = next {
			return Err(Error::UnvaiableOperatorDoubleUp(Token::Sub, next.clone()));
		} else if let Token::Sub = next {
			self.local += 1;
			return Ok(self.parse_independent()?);
		}

		let mut expr: Expr = self.parse_independent()?;

		let mut  continued: bool = false;
		if let Some(next) = self.peek() {
			match next {
				Token::Add | Token::Sub | Token::Mul | Token::Div => continued = true,
				_ => {
					if !next.is_a_fuction() {
						self.exprs.push(expr);
						expr = self.parse_rhs()?;
					} else {
						continued = true;
					}
				}
			};
		}

		let expr: Expr = Expr::Unary(Box::new(expr));

		if continued {
			self.exprs.push(expr);
			return self.parse_rhs();
		}
		Ok(expr)

	}

	fn parse_exponent_rhs(&mut self) -> Result<Expr, Error> {
		// function only called when `Exponent` is the next token
		self.local += 1;

		if let Some(next) = self.peek() {
			if let Token::Add | Token::Sub | Token::Mul | Token::Div | Token::Exponent = next {
				return Err(Error::UnvaiableOperatorDoubleUp(Token::Exponent, next.clone()));
			};
		} else {
			return Err(Error::ExpectedMoreTokens);	
		};

		let expr: Expr = self.parse_independent()?;
		let mut continued:bool = false;
		let mut rhs: Expr = expr;
		if let Some(next) = self.peek() {
			if let Token::Add | Token::Sub | Token::Mul | Token::Div | Token::LBrace | Token::Comma | Token::RBrace = next  {
				continued = true;
			} else if next.is_a_fuction() {
				continued = true;
			} else {
				self.exprs.push(rhs);
				rhs = self.parse_rhs()?
			}
		};

		let lhs:Expr;
		// Function called only after a value has been added to `exprs`
		unsafe {
			lhs = self.exprs.pop().unwrap_unchecked();
		}

		let expr:Expr = Expr::Power(Box::new(lhs), Box::new(rhs));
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
			let Some(Token::Underscore) = self.next_token() else {
				return Err(Error::UndefinedBase);
			};

			base = self._parse();

			let Some(Token::Underscore) = self.next_token() else {
				return Err(Error::MissingToken(Token::Underscore));
			};
		}

		let Some(Token::LBrace) = self.next_token() else {
			return Err(Error::MissingToken(Token::LBrace));
		};

		if let Token::FuncRef(func) = call {
			return self.parse_custom_function(func);
		}

		let expr: Expr = self.parse_independent()?;


		Ok(match call {
			Token::Sine => Expr::Sine(Box::new(expr)),
			Token::Cosine => Expr::Cosine(Box::new(expr)),
			Token::Tangent => Expr::Tangent(Box::new(expr)),
			Token::Asine => Expr::ASine(Box::new(expr)),
			Token::Acosine => Expr::ACosine(Box::new(expr)),
			Token::Atangent => Expr::ATangent(Box::new(expr)),
			Token::Logarithm => Expr::Log(Box::new(base?), Box::new(expr)),
			Token::NaturalLog => Expr::Log(Box::new(Expr::EulersNumber), Box::new(expr)),
			Token::Root => Expr::Root(Box::new(base?), Box::new(expr)),
			Token::Sqrt => Expr::Root(Box::new(Expr::Literal(2.0)), Box::new(expr)),
			_ => return Err(Error::UnexpectedIdentifier(call.clone())),
		})
		
	}

	fn parse_custom_function(&mut self, func: Function) -> Result<Expr, Error> {
		let mut params: Vec<Expr> = Vec::new();
			loop {
				if let Some(Token::Comma | Token::RBrace) = self.peek() {
					return Err(Error::MissingExpression);
				}

				let Err(error) = self._parse() else {
					unreachable!()
				};

				match error {
					Error::UnexpectedToken(Token::Comma) => {
						let Some(expr) = self.exprs.pop() else {
							return Err(Error::MissingExpression);
						};
						params.push(expr);
						continue;
					},
					Error::UnexpectedToken(Token::RBrace) => {
						let Some(expr) = self.exprs.pop() else {
							return Err(Error::MissingExpression);
						};
						params.push(expr);
						break;
					},
					_ => return Err(error),
				}
			}

			if params.len() != func.params.len() {
				return Err(Error::WrongNumberOfParams(params.len(), func.params.len()));
			}

			return Ok(Expr::FuncCall(func.name, params));

			// 'outer: loop {
			// 	let initial: Expr = self.parse_independent()?;
			// 	self.exprs.push(initial);
			// 	loop {
			// 		let error = match self.parse_rhs() {
			// 			Ok(expr) => {
			// 				self.exprs.push(expr);
			// 				continue;
			// 			},
			// 			Err(error) => error,
			// 		};
			// 		let Some(expr) = self.exprs.pop() else {
			// 			return Err(Error::SyntaxError);
			// 		};

			// 		params.push(expr);

			// 		match error {
			// 			UnexpectedToken(Token::Comma) => break,
			// 			UnexpectedToken(Token::RBrace) => break 'outer,
			// 			_ => return Err(error),
			// 		}
			// 	}
			// }
			// return Ok(Expr::FuncCall(value, params));
	}

	fn parse_primary(&mut self) -> Result<Expr, Error> {
		// Only called when a `LBrace` is peeked
		self.local += 1;

		let inside: Expr = self._parse()?;
		let Some(Token::RBrace) = self.next_token() else {
			return Err(Error::UnmatchedBracket);
		};

		let Some(next) = self.peek() else {
			return Ok(Expr::Primary(Box::new(inside)));
		};

		Ok(match next {
			Token::Literal(value) => Expr::Mul(Box::new(inside), Box::new(Expr::Literal(*value))),
			Token::VarRef(value) => Expr::Mul(Box::new(inside), Box::new(Expr::VarRef(value.clone()))),
			Token::Pi => Expr::Mul(Box::new(inside), Box::new(Expr::Pi)),
			Token::EulersNumber => Expr::Mul(Box::new(inside), Box::new(Expr::EulersNumber)),
			Token::ImaginaryNumber => Expr::Mul(Box::new(inside), Box::new(Expr::ImaginaryNumber)),
			_ => inside,
		})
	}

	#[inline]
	fn next_token(&mut self) -> Option<&Token> {
		if self.local >= self.tokens.len() {
			return None;
		}

		let token: &Token  = &self.tokens[self.local];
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