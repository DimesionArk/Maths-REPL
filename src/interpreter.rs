use std::{hint::unreachable_unchecked, ops};

use super::{
	CONFIG,
	Function,
};

use serde::{
	Deserialize,
	Serialize,
};

macro_rules! op_parse_sides {
	($lhs:expr, $rhs:expr, $type:path) => {
		if let Self::Literal(val, shift) = $lhs {
			(val, shift)
		} else {
			return $type(Box::new($lhs), Box::new($rhs));
		}
	};
}

macro_rules! merge_sides {
	($lhs:expr, $rhs:expr, $type:path, [ $a:ident, $b:ident: $e:expr ]) => {{

		let $a: Expr = if let Expr::Literal(_, _) = *$lhs {
			*$lhs
		} else {
			let lhs: Expr = $lhs.reduce();
			match lhs {
				Expr::Literal(_, _) => lhs,
				_ => return $type(Box::new(lhs), Box::new($rhs.reduce())),
			}
		};

		let $b: Expr = if let Expr::Literal(_, _) = *$rhs {
			*$rhs
		} else {
			let rhs: Expr = $rhs.reduce();
			match rhs {
				 Expr::Literal(_, _) => rhs,
				 _ => return $type(Box::new($a), Box::new(rhs)),
			}
		};

		return $e;
	}};
}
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
	FuncCall(Box<Function>, Vec<Expr>),
	Primary(Box<Self>),
	Literal(u128, i128),
	VarRef(String),
	EulersNumber,
	Pi,
	ImaginaryNumber,
	Equals(Box<Expr>, Box<Expr>),
	GreaterThan(Box<Expr>, Box<Expr>),
	LessThan(Box<Expr>, Box<Expr>),
}

impl ops::Add for Expr {
	type Output = Expr;

	fn add(self, rhs: Self) -> Self::Output {
		let mut lhs_vals: (u128, i128) = op_parse_sides!(self, rhs, Expr::Add);
		let mut rhs_vals: (u128, i128) = op_parse_sides!(rhs, self, Expr::Add);
		normalise_shifter(&mut lhs_vals, &mut rhs_vals);

		Self::Literal(lhs_vals.0 + rhs_vals.0, lhs_vals.1)
	}
}

impl ops::Sub for Expr {
	type Output = Expr;

	fn sub(self, rhs: Self) -> Self::Output {
		let mut lhs_vals: (u128, i128) = op_parse_sides!(self, rhs, Expr::Sub);
		let mut rhs_vals: (u128, i128) = op_parse_sides!(rhs, self, Expr::Sub);
		normalise_shifter(&mut lhs_vals, &mut rhs_vals);

		Self::Literal(lhs_vals.0 + rhs_vals.0, lhs_vals.1)
	}
}

impl ops::Mul for Expr {
	type Output = Expr;

	fn mul(self, rhs: Self) -> Self::Output {
		let lhs_vals: (u128, i128) = op_parse_sides!(self, rhs, Expr::Mul);
		let rhs_vals: (u128, i128) = op_parse_sides!(rhs, self, Expr::Mul);
		
		Self::Literal(lhs_vals.0 * rhs_vals.0, lhs_vals.1 + rhs_vals.1)
	}
}

impl ops::Div for Expr {
	type Output = Expr;

	fn div(self, rhs: Self) -> Self::Output {
		let lhs_vals: (u128, i128) = op_parse_sides!(self, rhs, Expr::Div);
		let rhs_vals: (u128, i128) = op_parse_sides!(rhs, self, Expr::Div);
		
		Self::Literal(lhs_vals.0 / rhs_vals.0, lhs_vals.1 - rhs_vals.1)
	}
}

impl Expr {
	pub(crate) fn pow(self, rhs: Self) -> Expr {
		let lhs_vals: (u128, i128) = op_parse_sides!(self, rhs, Expr::Power);
		let rhs_vals: (u128, i128) = op_parse_sides!(rhs, self, Expr::Power);

		// must turn into u32 as valuse higher than that would cause an overflow
		let Ok(pow1) = rhs_vals.0.try_into() else {
			return Expr::Power(Box::new(self), Box::new(rhs));
		};

		let Ok(pow2) = rhs_vals.1.try_into() else {
			return Expr::Power(Box::new(self), Box::new(rhs));
		};
		let val: u128 = lhs_vals.0.pow(pow1).pow(pow2);
		let shifter: i128 = lhs_vals.1.pow(pow1).pow(pow2);

		Self::Literal(val, shifter)
	}

	
	
	pub fn reduce(self) -> Self {
		match self {
			Self::Add(lhs, rhs) => merge_sides!(lhs, rhs, Self::Add, [a, b: a + b]),
			Self::Sub(lhs, rhs) => merge_sides!(lhs, rhs, Self::Sub, [a, b: a - b]),
			Self::Mul(lhs, rhs) => merge_sides!(lhs, rhs, Self::Mul, [a, b: a * b]),
			Self::Div(lhs, rhs) => merge_sides!(lhs, rhs, Self::Div, [a, b: a / b]),
			Self::Power(lhs, rhs) => merge_sides!(lhs, rhs, Self::Power, [a, b: a.pow(b)]),
			Self::Unary(expr) => return Self::Unary(Box::new(expr.reduce())),
			Self::Root(base, expr) => (),
			Self::Log(base, expr) => (),
			Self::Sine(expr) => (),
			Self::Cosine(expr) => (),
			Self::Tangent(expr) => (),
			Self::ArcSine(expr) => (),
			Self::ArcCosine(expr) => (),
			Self::ArcTangent(expr) => (),
			Self::Abs(expr) => (),
			Self::FuncCall(_, _) => return self.reduce_function(),
			Self::Factorial(expr) => (),
			Self::Primary(expr) => (),
			Self::Literal(_, _) => return self,
			Self::VarRef(_) => return self,
			Self::Pi => return self,
			Self::EulersNumber => return self,
			Self::ImaginaryNumber => return self,
			Self::Equals(lhs, rhs) => (),
			// true checks to be added
			Self::GreaterThan(lhs, rhs) => return Self::GreaterThan(Box::new(lhs.reduce()), Box::new(rhs.reduce())),
			Self::LessThan(lhs, rhs) => return Self::LessThan(Box::new(lhs.reduce()), Box::new(rhs.reduce())),
		}
		return Self::ImaginaryNumber;
	}
	
	fn reduce_function(self) -> Self {
		let expand: bool;
		unsafe { expand = CONFIG.expand_functions; }

		if !expand {
			let Self::FuncCall(func, params) = self else {
				unsafe { unreachable_unchecked(); }
			};
			
			let mut reduced: Vec<Self> = Vec::new();
			for expr in params {
				reduced.push(expr.reduce());
			}
			return Self::FuncCall(func, reduced);
		}
		
		return Self::ImaginaryNumber;
	}
}

#[inline]
fn normalise_shifter(lhs: &mut (u128, i128), rhs: &mut (u128, i128)) {
	let dif: i128 = lhs.1 - rhs.1;
		if dif > 0 {
			lhs.0 *= 10 ^ dif as u128;
			lhs.1 /= 10 ^ dif;
		} else if dif < 0 {
			rhs.0 *= 10 ^ dif as u128;
		}
}

// macro_rules! interpret {
// 	($expr:tt) => {
		
// 	};
// }
