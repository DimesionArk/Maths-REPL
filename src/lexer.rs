<<<<<<< HEAD
use std::str::Chars;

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
	Operation(OperationToken),
	Value(ValueToken),
	Syntax(SyntaxToken),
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
			None => self.input.next(),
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