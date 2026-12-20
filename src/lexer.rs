//! # Lexer
//!
//! The 'lexer' module takes a string and crates to a set of tokens based on the characters,
//! for the parser to use.
//!
//! It should return a vector of `Tokens` but in the case of an error being found will return a `lexerError`.
//!
//! Senarios in which a `LexerError` is returned include: When an unrecognised character is found. When
//! multiple '.' are found in one literal.
//!
//! # Example
//! ```
//! # use maths_REPL::{Function, Token::{self, *}, Lexer};
//!
//! let equation: &str = "9a + 2";
//! let functions: Vec<Function> = Vec::new();
//!
//! // Create with a string slice for the equation and the functions you wish to use.
//! let mut lexer = Lexer::new(equation, &functions);
//! // Transelates the string slice into tokens.
//! let tokens = lexer.tokenise().unwrap();
//!
//! assert_eq!(tokens.clone(), vec![Literal(9.0), VarRef("a".to_string()), Add, Literal(2.0)]);
//! ```

#[cfg(test)]
#[path = "Tests/lexer_unit_tests.rs"]
mod lexer_unit_tests;

use super::{Error, Function};
use std::str::Chars;

/// Holds all the tokens, that the string is being translated in to.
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
		if let Token::FuncRef(_)
		| Token::Sine
		| Token::Cosine
		| Token::Tangent
		| Token::Asine
		| Token::Acosine
		| Token::Atangent
		| Token::Logarithm
		| Token::NaturalLog
		| Token::AbsoluteValue
		| Token::Root
		| Token::Sqrt = self
		{
			true
		} else {
			false
		}
	}
}

/// Cycles through a string, allowing one(1) character of look ahead
/// and removes whitespace characters.
#[derive(Debug, Clone)]
struct Buffer<'a> {
	input: Chars<'a>,
	peeked: Option<char>,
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

	/// Returns the next character of the inputed string.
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
	/// but if method has been called before without read being called,
	/// `peeked` will still have a value and that will be returned.
	fn peek(&mut self) -> Option<&<Self as Iterator>::Item> {
		if let None = self.peeked {
			self.peeked = self.next();
		}
		self.peeked.as_ref()
	}
}

/// # Lexer
///
/// This struct is the facilitator of the tokenising process, it stores the
/// iterator for the inputed string, a vector for the functions that have been
/// defined by the user, and a vector to store the tokens translated by the
/// program.
///
#[derive(Debug, Clone)]
pub struct Lexer<'a> {
	input: Buffer<'a>,
	functions: &'a Vec<Function>,
	pub tokens: Vec<Token>,
}

impl<'a> Lexer<'a> {
	/// Creates a new instance of the Lexer struct; using a string slice to
	/// create an iterator in the form of the `buffer` struct, and takes a
	/// reference to a vector of the `Function` struct — which should be
	/// handled by the `Interface` struct if used as intended.
	///
	/// # Example
	/// ```rust
	/// # use maths_REPL::{Function, Token, Lexer};
	///
	/// let equation: &str = "1 + 1";
	/// let functions: Vec<Function> = Vec::new();
	/// let mut lexer = Lexer::new(&equation, &functions);
	/// ```
	///
	pub fn new(value: &'a str, functions: &'a Vec<Function>) -> Self {
		Lexer {
			input: Buffer::from(value),
			functions,
			tokens: Vec::new(),
		}
	}

	/// Turns the stored String into a set of tokens for parsing,
	/// through matching the charaters with possible senarios.
	///
	/// # Example
	/// ```
	/// # use maths_REPL::{Function, Token, Lexer} ;
	///
	/// // Setup
	/// let equation: &str = "1 + 1";
	/// let functions: Vec<Function> = Vec::new();
	/// let mut lexer = Lexer::new(&equation, &functions);
	///
	/// lexer.tokenise();
	///
	/// assert_eq!(lexer.tokens, vec![Token::Literal(1.0), Token::Add, Token::Literal(1.0)]);
	/// ```
	///
	/// Turns the characters from the sting slice (`"1+1"`) into tokens `Literal(1.0)`, `Add`.
	///
	/// The tokenising of a string is done through matching of characters,
	/// for most viable characters this can be an immediate translation.
	/// For alphanumeric characters though it calls the appropriate method.
	/// Numbers or '.' will call the `lex_literal()` method.
	/// Letters will call the `lex_alphabetic_token()` method
	///
	pub fn tokenise(&mut self) -> Result<Vec<Token>, Error> {
		loop {
			let token: Token;
			let Some(next): Option<&char> = self.input.peek() else {
				break;
			};
			token = match next {
				'+' => Token::Add,
				'-' => Token::Sub,
				'*' => Token::Mul,
				'/' => Token::Div,
				'!' => Token::Factorial,
				'^' => Token::Exponent,
				'0'..='9' | '.' => {
					let Err(err) = self.lex_literal() else {
						continue;
					};
					return Err(err);
				},
				',' => Token::Comma,
				'=' => Token::Equals,
				'<' => Token::LessThan,
				'>' => Token::GreaterThan,
				'_' => Token::Underscore,
				'(' => Token::LBrace,
				')' => Token::RBrace,
				'{' => Token::LCurlyBrace,
				'}' => Token::RCurlyBrace,
				'[' => Token::LSquareBrace,
				']' => Token::RSquareBrace,
				'|' => Token::Pipe,
				'A'..='Z' | 'a'..='z' => {
					self.lex_alphabetic_token();
					continue;
				},
				_ => return Err(Error::UnexpectedChar(*next)),
			};

			self.tokens.push(token);
			let _ = self.input.next();
		}
		Ok(self.tokens.clone())
	}

	/// Looks at all alphanumeric characters following an alphabetic character and determins what it is representing.
	/// Possible options are `VariableRef`, `FunctionCall`, a constant or a standard mathimatical function.
	///
	///  # Example
	/// ```
	/// # use maths_REPL::{Function, Token, Lexer};
	///
	/// // Setup
	/// let equation: &str = "ln(4)";
	/// let functions: Vec<Function> = Vec::new();
	/// let mut lexer: Lexer = Lexer::new(equation, &functions);
	///
	/// // This will use the `lex_alphabetic_token()` method
	/// // to translate "ln" to the `NaturalLog` Token
	/// lexer.tokenise();
	///
	/// assert_eq!(lexer.tokens, vec![Token::NaturalLog, Token::LBrace, Token::Literal(4.0), Token::RBrace]);
	/// ```
	///  
	/// This fuction processes `"ln"` to get the `NaturalLog` Token in the example.
	///
	///	All other pre-defined functions and constants work in this way — where the
	/// string of the alphanumeric Characters following the initial letter are copied into a
	/// string. The String is then matched with the pre-defined functions and constants.
	///
	/// If the string does not match a pre-defined token then all the custom functions
	/// are checked to see if they match, and if none of those fit then the string is
	/// split into variable definitions; so that each one is a letter that could be
	/// followed by some numbers.
	///
	fn lex_alphabetic_token(&mut self) {
		let mut buf = String::with_capacity(4);
		// must be safe as it is a letter
		unsafe {
			buf.push(self.input.next().unwrap_unchecked());
		};

		loop {
			let Some(next): Option<&char> = self.input.peek() else {
				break;
			};

			if !next.is_alphanumeric() {
				break;
			}

			buf.push(*next);
			self.input.next();
		}

		self.tokens.push(match buf.as_str() {
			"e" => Token::EulersNumber,
			"PI" | "Pi" | "pi" => Token::Pi,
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
				// Must be a letter, as that is the condition which calls this method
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

					self.tokens.push(match name.as_str() {
						"e" => Token::EulersNumber,
						"i" => Token::ImaginaryNumber,
						"p" | "P" if let 'i' | 'I' = c => { 
							self.tokens.push(Token::Pi);
							name.clear();

							if let None = self.input.peek() {
								break;
							}
							continue;
						},
						_ => Token::VarRef(name.clone()),
					});

					name.clear();
					name.push(c);
				}
				return;
			},
		});
	}

	/// Called when a numeric character or '.' is found.
	/// When called continues until all following numeric values have been moved to a seperate string,
	/// or if a singular '.' is found. If mutiple '.' characters found returns an Error.
	///
	/// # Example
	/// ```
	/// # use maths_REPL::{Function, Token, Lexer};
	///
	/// // Setup
	/// let equation: &str = "3.1415";
	/// let functions: Vec<Function> = Vec::new();
	/// let mut lexer: Lexer = Lexer::new(equation, &functions);
	///
	/// // When the character '3' gets matched as a numeral,
	/// // this calls the `lex_literal()` method,
	/// // and turns "3.1415" into a `literal` Token.
	/// lexer.tokenise();
	///
	/// assert_eq!(lexer.tokens, vec![Token::Literal(3.1415)]);
	/// ```
	fn lex_literal(&mut self) -> Result<(), Error> {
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
				let value: f64;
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
					return Err(Error::MultipleDecimalPlaces);
				}
				decimal_place = true;
			}

			buf.push(*next);
			let _ = self.input.next();
		}
	}
}
