//! # Lexer
//! 
//! The 'lexer' modual takes a string and crates to a set of tokens based on the characters,
//! for the parser to use.
//! 
//! It should return a vector of `Tokens` but in the case of an error being found will return a `lexerError`.
//! 
//! Senarios in which a `LexerError` is returned include:
//! 
//! 
//! # Example
//! ```
//! let equation = "9a + 2"
//! let functions = Vec::new();
//! 
//! // Create with a string slice for the equation and the functions you wish to use. 
//! let lexer = Lexer::new(equation, functions);
//! // Transelates the string slice into tokens.
//! let tokens = lexer.tokenise();
//! 
//! assert_eq!(tokens, Ok(vec![Literal(9.0), Variable("a"), Add, Literal(2.0)]));
//! ```

use std::str::Chars;

use super::{Function, Error};

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
	Add,
	Sub,
	Mul,
	Div,
	Factorial,
	Exponent,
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
	AbsoluteValue,
	FuncRef(Function),
	EulersNumber,
	Pi,
	ImaginaryNumber,
	VarRef(String),
	Literal(f64),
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
	Pipe,
}

impl Token {
	#[inline]
	pub fn is_a_fuction(&self) -> bool {
		if let Token::FuncRef(_) | Token::Sine | Token::Cosine | Token::Tangent |
		 Token::Asine | Token::Acosine | Token::Atangent | Token::Logarithm |
		  Token::NaturalLog | Token::AbsoluteValue | Token::Root | Token::Sqrt = self {
			true
		} else {
			false
		}
	}
}

// impl Display for Token {
// 	fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
// 		match self {
// 			Token::VariableRef(value) => write!(fmt, "{value:?}"),
// 			Token::FunctionRef(value) => write!(fmt, "{value:?}"),
// 			Token::Literal(value) => write!(fmt, "{value:?}"),
// 			_ => write!(fmt, "{self:?}"),
// 		}
// 	}
// }

/// Cycles through a string, allowing one(1) character of look ahead and removes whitespace characters.
#[derive(Debug, Clone)]
struct Buffer<'a> {
	input: Chars<'a>,
	peeked: Option<char>
}

impl<'a> From<&'a str> for Buffer<'a> {
	fn from(value: &'a str) -> Self {
		Self {
			input: value.chars(),
			peeked: None,
		}
	}
}

impl Iterator for Buffer<'_> {
	type Item = char;

	/// Returns the next character of the string.
	/// Will keep looking through the string until a non-whitespace character is found.
	/// If the `peek()` method has been called it returns that value.
	#[inline]
	fn next(&mut self) -> Option<Self::Item> {
		match self.peeked {
			None => loop {
				let next: char = self.input.next()?;
				if next.is_whitespace() {
					continue;
				}
				return Some(next);
			},	
			_ => self.peeked.take(),
		}
	}
	
}

impl Buffer<'_> {
	#[inline]
	/// Returns the next character of the string,
	/// but if already called before next will return that value.
	fn peek(&mut self) -> Option<&<Self as Iterator>::Item> {
		if let None = self.peeked {
			self.peeked = self.next();
		}
		self.peeked.as_ref()
	}
} 

#[derive(Debug, Clone)]
pub struct Lexer<'a> {
	input: Buffer<'a>,
	functions: &'a Vec<Function>,
	pub tokens: Vec<Token>,
}

impl<'a> Lexer<'a> {
	pub fn new(value: &'a str, functions: &'a Vec<Function>) -> Self {
		Lexer { input: Buffer::from(value), functions: functions, tokens: Vec::new() }
	}
	
	/// Turns the stored String into a set of tokens for parsing,
	/// through matching the charaters with possible senarios.
	/// 
	/// # Example
	/// ```
	/// let equation = "1 + 1";
	/// let functions = Vec::new();
	/// let lexer = Lexer::new(equation, functions);
	/// 
	/// lexer.tokenise();
	/// 
	/// assert_eq!(lexer.tokens, vec![Ok(Token::Literal(1.0)), Ok(Token::Add), Ok(Token::Literal(1.0))]);
	/// ```
	/// 
	/// Turns the characters from the sting slice (`"1+1"`) into tokens `Literal(1.0)`, `Add`.
	/// 
	pub fn tokenise(&mut self) -> Result<&Vec<Token>, Error>{
		loop {
			let token: Result<Token, Error>;
			let Some(next): Option<&char> = self.input.peek() else {
				break;
			};
			token = match next {
				'+' => Ok(Token::Add),
				'-' => Ok(Token::Sub),
				'*' => Ok(Token::Mul),
				'/' => Ok(Token::Div),
				'!' => Ok(Token::Factorial),
				'^' => Ok(Token::Exponent),
				'e' => Ok(Token::EulersNumber),
				'0'..='9' | '.' => {
					let Err(err) = self.lex_literal() else {
						continue;
					};
					Err(err)
				},
				',' => Ok(Token::Comma),
				'=' => Ok(Token::Equals),
				'<' => Ok(Token::LessThan),
				'>' => Ok(Token::GreaterThan),
				'_' => Ok(Token::Underscore),
				'(' => Ok(Token::LBrace),
				')' => Ok(Token::RBrace),
				'{' => Ok(Token::LCurlyBrace),
				'}' => Ok(Token::RCurlyBrace),
				'[' => Ok(Token::LSquareBrace),
				']' => Ok(Token::RSquareBrace),
				'|' => Ok(Token::Pipe),
				'A'..='Z' | 'a'..='z' => {
					self.lex_alphabetic_token();
					continue;
				},
				_ => Err(Error::UnexpectedChar(*next)),
			};
			self.tokens.push(token?);
			let _ = self.input.next();
		}
		Ok(&self.tokens)
	}

	/// Looks at all alphanumeric characters following an alphabetic character and determins what it is representing. 
	/// Possible options are `VariableRef`, `FunctionCall`, a constant or a standard mathimatical function.
	/// 
	///  # Example
	/// ```
	/// let equation = "ln(4)";
	/// let functions = Vec::new();
	/// let lexer = Lexer::new(equation, functions);
	/// lexer.tokenise();
	/// 
	/// assert_eq!(lexer.tokens, vec![Ok(Token::NaturalLog), Ok(Token::RBrace), Ok(Token::Literal(4.0)), Ok(Token::LBrace)]);
	/// ```
	///  
	/// This fuction processes `"ln"` to get the `NaturalLog` Token.
	/// 
	fn lex_alphabetic_token(&mut self) {
		let mut buf = String::with_capacity(4);
		// must be safe as it is a letter
		unsafe {
			buf.push(self.input.next().unwrap_unchecked());
		};

		loop {
			let Some(next): Option<&char> = self.input.peek() else { break; };

			if !next.is_alphanumeric() { break; }

			buf.push(*next);
			self.input.next();
		}

		self.tokens.push(match buf.as_str() {
			"e" => Token::EulersNumber,
			"PI" => Token::Pi,
			"Pi" => Token::Pi,
			"pi" => Token::Pi,
			"i" => Token::ImaginaryNumber,
			"sqrt" => Token::Sqrt,
			"rt" => Token::Root,
			"ln" => Token::NaturalLog,
			"log" => Token::Logarithm,
			"sin" => Token::Sine,
			"cos" => Token::Cosine,
			"tan" => Token::Tangent,
			"asin" => Token::Asine,
			"acos" => Token::Acosine,
			"atan" => Token::Atangent,
			"abs" => Token::AbsoluteValue,
			_ => {
				for func in self.functions.iter() {
					if buf == func.name {
						self.tokens.push(Token::FuncRef(func.clone()));
						return;
					}
				}

				let mut iter: Chars<'_> = buf.chars().into_iter();
				let mut name: String;
				// Must be a letter, as no value and any other character would be in a seperate branch of the program.
				unsafe {
					name = iter.next().unwrap_unchecked().to_string();
				};
				loop {
					let Some(c) = iter.next() else {
						self.tokens.push(Token::VarRef(name));
						break;
					};

					if c.is_numeric() {
						name.push(c);
						continue;
					}
					self.tokens.push(Token::VarRef(name.clone()));
					name.clear();
				}
				return;
			},
		});

	}

	fn lex_literal(&mut self) -> Result<(), Error>{
		let mut buf: String = String::with_capacity(15);
		let mut decimal_place: bool = false;
		// must be a number or '.'
		unsafe {
			buf.push(self.input.next().unwrap_unchecked());
		};
		if buf == "." {
			decimal_place = true;
		}
		
		loop {
			let Some(next): Option<&char> = self.input.peek() else {
				let value:f64;
				// the only chars added to the string were numbers and '.'
				unsafe {
					value = buf.parse::<f64>().unwrap_unchecked();
				};
				self.tokens.push(Token::Literal(value));
				return Ok(());
			};

			if !next.is_numeric() {
				if *next != '.' {
					let value: f64;
					// the only chars added to the string were numbers and '.'
					unsafe {
						value = buf.parse::<f64>().unwrap_unchecked();
					}
					self.tokens.push(Token::Literal(value));
					return Ok(());
				} else if decimal_place {
					return Err(Error::MultipleDecimalPlaces)
				}
			}

			buf.push(*next);
			let _ = self.input.next();
		}
	}
}