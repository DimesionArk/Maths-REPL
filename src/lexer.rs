<<<<<<< HEAD
use std::str::Chars;

use crate::lexer::{LexingError::UnexpectedChar, ValueToken::Reference};

enum OperationToken {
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
	Tanangent,
	Asine,
	Acosine,
	Atanangent,
	AbsoluteValue,
}

enum ValueToken {
	EulersNumber,
	Pi,
	ImaginaryNumber,
	Reference(String),
	Literal(f64),
}

enum SyntaxToken {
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

enum Token {
	Operation(OperationToken),
	Value(ValueToken),
	Syntax(SyntaxToken),
}

enum LexingError {
	UnexpectedChar(char),
	MultipleDecimalPlaces,
}

#[derive(Debug)]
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
	fn peek(&mut self) -> Option<&<Self as Iterator>::Item> {
		if let None = self.peeked {
			self.peeked = self.next();
		}
		self.peeked.as_ref()
	}
} 

struct Lexer<'a> {
	input: Buffer<'a>
=======
enum OperationToken {
	Add,
	Sub,
	Mul,
	Div,
	Exponent,
	Root,
	Logarithm,
	Ln,
	Sine,
	Cosine,
	Tanangent,
	FuctionCall { name: char },
	AbsoluteValue,
}

enum ValueToken {
	EulersNumber,
	Pi,
	ImaginaryNumber,
	VariableRef,
	Literal,
}

enum SyntaxToken {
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

}

enum Token {
	Operation(OperationTokens),
	Value(ValueToken),
	Syntax(SyntaxToken),
}

struct Buffer<'a> {
	input: Chars<'a>,
	peeked: Option<char>
}

impl<'a> From<'a> for Buffer<'a> {
	fn from(value: &'a str) -> Self {
		Self {
			input: Value.Chars(),
			peeked: None,
		}
	}
}

impl Iterator for Buffer {
	type Item = char;

	#[inline]
	fn next(&mut self) -> Option<Self::Item> {
		match self.peeked {
			None => self.input.next(),
			_ => self.peeked.take(),
		}
	}
	
}

impl Buffer<'_> {
	#[inline]
	fn peek(&mut self) -> Option<&<Self as Iterator>::Item> {
		if let None = self.peeked {
			self.peeked = self.read();
		}
		self.peeked.as_ref()
	}
} 

struct Lexer {
	input: String
>>>>>>> ae52758 (started the Lexer buy adding some tokens)
}

impl<'a> Lexer<'a> {
	fn new(value: &'a str) -> Self {
		Lexer { input: Buffer::from(value) }
	}

	fn tokenise(&mut self) -> Vec<Result<Token, LexingError>> {
		let mut tokens: Vec<Result<Token,LexingError>> = vec![];
		loop {
			let token: Result<Token, LexingError>;
			let Some(next): Option<&char> = self.input.peek() else {
				break;
			};
			token = match next {
				'+' => Ok(Token::Operation(OperationToken::Add)),
				'-' => Ok(Token::Operation(OperationToken::Add)),
				'*' => Ok(Token::Operation(OperationToken::Add)),
				'/' => Ok(Token::Operation(OperationToken::Add)),
				'!' => Ok(Token::Operation(OperationToken::Factorial)),
				'^' => Ok(Token::Operation(OperationToken::Exponent)),
				'e' => Ok(Token::Value(ValueToken::EulersNumber)),
				'0'..='9' | '.' => self.lex_literal(),
				',' => Ok(Token::Syntax(SyntaxToken::Comma)),
				'=' => Ok(Token::Syntax(SyntaxToken::Equals)),
				'<' => Ok(Token::Syntax(SyntaxToken::LessThan)),
				'>' => Ok(Token::Syntax(SyntaxToken::GreaterThan)),
				'_' => Ok(Token::Syntax(SyntaxToken::Underscore)),
				'(' => Ok(Token::Syntax(SyntaxToken::LBrace)),
				')' => Ok(Token::Syntax(SyntaxToken::RBrace)),
				'{' => Ok(Token::Syntax(SyntaxToken::LCurlyBrace)),
				'}' => Ok(Token::Syntax(SyntaxToken::RCurlyBrace)),
				'[' => Ok(Token::Syntax(SyntaxToken::LSquareBrace)),
				']' => Ok(Token::Syntax(SyntaxToken::RSquareBrace)),
				'|' => Ok(Token::Syntax(SyntaxToken::Pipe)),
				'A'..='Z' | 'a'..='z' => self.lex_alphabetic_token(),
				_ => Err(LexingError::UnexpectedChar(*next))
			};
			tokens.push(token);
		}
		tokens
	}

	fn lex_alphabetic_token(&mut self) -> Result<Token, LexingError> {
		let mut buf = String::with_capacity(4);
		// must be safe as it is a letter
		unsafe {
			buf.push(self.input.next().unwrap_unchecked());
		};

		loop {
			let Some(next): Option<&char> = self.input.peek() else {
				return Ok(Token::Value(ValueToken::Reference(buf)));
			};

			if !next.is_alphanumeric() {
				break;
			}

			buf.push(*next);
			self.input.next();
		}

		Ok(match buf.as_str() {
			"e" => Token::Value(ValueToken::EulersNumber),
			"PI" => Token::Value(ValueToken::Pi),
			"Pi" => Token::Value(ValueToken::Pi),
			"pi" => Token::Value(ValueToken::Pi),
			"i" => Token::Value(ValueToken::ImaginaryNumber),
			"sqrt" => Token::Operation(OperationToken::Sqrt),
			"rt" => Token::Operation(OperationToken::Root),
			"ln" => Token::Operation(OperationToken::NaturalLog),
			"log" => Token::Operation(OperationToken::Logarithm),
			"sin" => Token::Operation(OperationToken::Sine),
			"cos" => Token::Operation(OperationToken::Cosine),
			"tan" => Token::Operation(OperationToken::Tanangent),
			"asin" => Token::Operation(OperationToken::Asine),
			"acos" => Token::Operation(OperationToken::Acosine),
			"atan" => Token::Operation(OperationToken::Atanangent),
			"abs" => Token::Operation(OperationToken::AbsoluteValue),
			_ => Token::Value(ValueToken::Reference(buf)),
		})

	}

	fn lex_literal(&mut self) -> Result<Token, LexingError> {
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
				return Ok(Token::Value(ValueToken::Literal(value)));
			};

			if !next.is_numeric() {
				if *next != '.' {
					let value: f64;
					// the only chars added to the string were numbers and '.'
					unsafe {
						value = buf.parse::<f64>().unwrap_unchecked();
					}
					return Ok(Token::Value(ValueToken::Literal(value)));
				} else if decimal_place {
					return Err(LexingError::MultipleDecimalPlaces);
				}
			}

			buf.push(*next);
			let _ = self.input.next();
		}
	}
}