use std::{hint::unreachable_unchecked, ops, str::Chars};

use super::{CONFIG, Error, Function};
use serde::{Deserialize, Serialize};

macro_rules! parse_op_sides {
	($lhs:expr, $rhs:expr, $type:path) => {
		if let Self::Literal(val, shift) = $lhs {
			(val, shift)
		} else {
			return $type(Box::new($lhs), Box::new($rhs));
		}
	};
}

macro_rules! replace_variables {
	($expr:expr, $type:path, $param_names:expr, $params:expr) => {
		
	};
}

// macro_rules! reduce {
// 	($type:path, $expr:expr) => {
// 		$type(Box::new($expr.reduce()))
// 	};
// 	($type:path, $lhs:expr, $rhs:expr) => {
// 		$type(Box::new($lhs.reduce()), Box::new($rhs.reduce()))
// 	};
// }

// macro_rules! merge_sides {
// 	($lhs:expr, $rhs:expr, $type:path, [ $a:ident, $b:ident: $e:expr ]) => {{
// 		let lhs: Expr = $lhs.reduce();
// 		let $a: Expr = match lhs {
// 			Expr::Literal(_, _) => lhs,
// 			_ => return $type(Box::new(lhs), Box::new($rhs.reduce())),
// 		};

// 		let rhs: Expr = $rhs.reduce();
// 		let $b: Expr = match rhs {
// 			Expr::Literal(_, _) => rhs,
// 			_ => return $type(Box::new($a), Box::new(rhs)),
// 		};

// 		return $e;
// 	}};
// }

#[inline]
fn GDC(x: u128, y: u128) -> u128 {
	// Euclid's GDC algorithem
	let mut x: u128 = x;
	let mut y: u128 = y;
	while y != 0 {
		let t: u128 = y;
		y = x % t;
		x = t;
	}
	x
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

#[inline]
pub fn produce_literal(buf: String, shift: i128) -> (u128, i128) {
	let mut shifted_by: usize = 0;
	let mut nums: Chars<'_> = buf.chars();
	loop {
		match nums.next_back() {
			None => return (0, 0),
			Some('0') => shifted_by += 1,
			_ => break,
		}
	}

	let val: u128;
	// the only chars added to the string were numbers
	unsafe {
		val = buf[..buf.len() - shifted_by]
			.parse::<u128>()
			.unwrap_unchecked();
	}
	return (val, shift + shifted_by as i128);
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
		let mut lhs_vals: (u128, i128) = parse_op_sides!(self, rhs, Expr::Add);
		let mut rhs_vals: (u128, i128) = parse_op_sides!(rhs, self, Expr::Add);
		normalise_shifter(&mut lhs_vals, &mut rhs_vals);

		Self::Literal(lhs_vals.0 + rhs_vals.0, lhs_vals.1)
	}
}

impl ops::Sub for Expr {
	type Output = Expr;

	fn sub(self, rhs: Self) -> Self::Output {
		let mut lhs_vals: (u128, i128) = parse_op_sides!(self, rhs, Expr::Sub);
		let mut rhs_vals: (u128, i128) = parse_op_sides!(rhs, self, Expr::Sub);
		normalise_shifter(&mut lhs_vals, &mut rhs_vals);

		Self::Literal(lhs_vals.0 + rhs_vals.0, lhs_vals.1)
	}
}

impl ops::Mul for Expr {
	type Output = Expr;

	fn mul(self, rhs: Self) -> Self::Output {
		let lhs_vals: (u128, i128) = parse_op_sides!(self, rhs, Expr::Mul);
		let rhs_vals: (u128, i128) = parse_op_sides!(rhs, self, Expr::Mul);

		Self::Literal(lhs_vals.0 * rhs_vals.0, lhs_vals.1 + rhs_vals.1)
	}
}

impl ops::Div for Expr {
	type Output = Expr;

	fn div(self, rhs: Self) -> Self::Output {
		let lhs_vals: (u128, i128) = parse_op_sides!(self, rhs, Expr::Div);
		let rhs_vals: (u128, i128) = parse_op_sides!(rhs, self, Expr::Div);

		if lhs_vals.0 % rhs_vals.0 == 0 {
			return Self::Literal(lhs_vals.0 / rhs_vals.0, lhs_vals.1 - rhs_vals.1);
		}

		let mut shift: i128 = lhs_vals.1 - rhs_vals.1;
		let num: u128 = match shift {
			0..7 => {
				let val: u128 = lhs_vals.0 * (10 as u128).pow(shift as u32);
				shift = 0;
				val
			},
			7..=i128::MAX => {
				let val: u128 = lhs_vals.0 * (10 as u128).pow(7);
				shift -= 7;
				val
			},
			_ => {
				let divisor: u128 = GDC(lhs_vals.0, rhs_vals.0);
				return Self::Div(
					Box::new(Self::Literal(lhs_vals.0 / divisor, 0)),
					Box::new(Self::Literal(rhs_vals.0 / divisor, -shift)),
				);
			},
		};

		let divisor: u128 = GDC(num, rhs_vals.0);
		let num: u128 = num / divisor;
		let val: (u128, i128) = produce_literal(num.to_string(), shift);

		Self::Div(
			Box::new(Self::Literal(val.0, val.1)),
			Box::new(Self::Literal(rhs_vals.0 / divisor, 0)),
		)
	}
}

impl Expr {
	pub(crate) fn pow(self, rhs: Self) -> Expr {
		let lhs_vals: (u128, i128) = parse_op_sides!(self, rhs, Expr::Power);
		let rhs_vals: (u128, i128) = parse_op_sides!(rhs, self, Expr::Power);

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
			Self::Add(lhs, rhs) => lhs.reduce() + rhs.reduce(),
			Self::Sub(lhs, rhs) => lhs.reduce() - rhs.reduce(),
			Self::Mul(lhs, rhs) => lhs.reduce() * rhs.reduce(),
			Self::Div(lhs, rhs) => lhs.reduce() / rhs.reduce(),
			Self::Power(lhs, rhs) => lhs.reduce().pow(rhs.reduce()),
			Self::Unary(expr) => return Self::Unary(Box::new(expr.reduce())),
			Self::FuncCall(_, _) => return self.reduce_function(),
			// Self::Root(base, expr) => (),
			// Self::Log(base, expr) => (),
			// Self::Sine(expr) => (),
			// Self::Cosine(expr) => (),
			// Self::Tangent(expr) => (),
			// Self::ArcSine(expr) => (),
			// Self::ArcCosine(expr) => (),
			// Self::ArcTangent(expr) => (),
			// Self::Abs(expr) => reduce!(Expr::Abs, expr)
			// | Self::Factorial(expr)
			// | Self::Primary(expr) => return reduce!(self, expr),

			Self::Literal(_, _)
			| Self::VarRef(_)
			| Self::Pi
			| Self::EulersNumber
			| Self::ImaginaryNumber => return self,
			// true checks to be added
			Self::Equals(lhs, rhs) => {
				return Self::Equals(Box::new(lhs.reduce()), Box::new(rhs.reduce()));
			},
			Self::GreaterThan(lhs, rhs) => {
				return Self::GreaterThan(Box::new(lhs.reduce()), Box::new(rhs.reduce()));
			},
			Self::LessThan(lhs, rhs) => {
				return Self::LessThan(Box::new(lhs.reduce()), Box::new(rhs.reduce()));
			},
			_ => Self::ImaginaryNumber,
		}
	}

	fn reduce_function(self) -> Self {
		let expand: bool;
		unsafe {
			expand = CONFIG.expand_functions;
		}

		let Self::FuncCall(func, params) = self else {
			unsafe {
				unreachable_unchecked();
			}
		};

		if !expand {
			let mut reduced: Vec<Self> = Vec::new();
			for expr in params {
				reduced.push(expr.reduce());
			}
			return Self::FuncCall(func, reduced);
		}

		let expr: Expr = func.equation.find_variables(&func.params, &params).unwrap();
		expr.reduce()
	}

	fn find_variables(self, param_names: &Vec<String>, params: &Vec<Expr>) -> Result<Expr, Error> {

		Ok(match self {
			Self::VarRef(ref name) => {
				for index in 0..param_names.len() {
					if *name == param_names[index] {
						return Ok(params[index].clone());
					}
				}
				self
			},
			Self::Add(lhs, rhs) => Self::Add(
				Box::new(lhs.find_variables(param_names, params)?),
				Box::new(rhs.find_variables(param_names, params)?),
			),
			Self::Sub(lhs, rhs) => Self::Sub(
				Box::new(lhs.find_variables(param_names, params)?),
				Box::new(rhs.find_variables(param_names, params)?),
			),
			Self::Mul(lhs, rhs) => Self::Mul(
				Box::new(lhs.find_variables(param_names, params)?),
				Box::new(rhs.find_variables(param_names, params)?),
			),
			Self::Div(lhs, rhs) => Self::Div(
				Box::new(lhs.find_variables(param_names, params)?),
				Box::new(rhs.find_variables(param_names, params)?),
			),
			Self::Power(lhs, rhs) => Self::Power(
				Box::new(lhs.find_variables(param_names, params)?),
				Box::new(rhs.find_variables(param_names, params)?),
			),
			Self::Unary(expr) => Self::Unary(Box::new(expr.find_variables(param_names, params)?)),
			Self::FuncCall(func, parameters) => {
				let mut prossesed: Vec<Expr> = Vec::new();
				for param in parameters {
					prossesed.push(param.find_variables(param_names, params)?);
				}
				Self::FuncCall(func, prossesed)
			},
			Self::Root(lhs, rhs) => Self::Root(
				Box::new(lhs.find_variables(param_names, params)?),
				Box::new(rhs.find_variables(param_names, params)?),
			),
			Self::Log(lhs, rhs) => Self::Log(
				Box::new(lhs.find_variables(param_names, params)?),
				Box::new(rhs.find_variables(param_names, params)?),
			),
			Self::Sine(expr) => Self::Sine(Box::new(expr.find_variables(param_names, params)?)),
			Self::Cosine(expr) => Self::Cosine(Box::new(expr.find_variables(param_names, params)?)),
			Self::Tangent(expr) =>
				Self::Tangent(Box::new(expr.find_variables(param_names, params)?)),
			Self::ArcSine(expr) =>
				Self::ArcSine(Box::new(expr.find_variables(param_names, params)?)),
			Self::ArcCosine(expr) =>
				Self::ArcCosine(Box::new(expr.find_variables(param_names, params)?)),
			Self::ArcTangent(expr) =>
				Self::ArcTangent(Box::new(expr.find_variables(param_names, params)?)),
			Self::Factorial(expr) =>
				Self::Factorial(Box::new(expr.find_variables(param_names, params)?)),
			Self::Primary(expr) =>
				Self::Primary(Box::new(expr.find_variables(param_names, params)?)),
			Self::Pi | Self::EulersNumber | Self::ImaginaryNumber => self,
			_ => return Err(Error::UnexpectedExpr(self)),
		})
	}

	// fn reduce_equals_expr(self) -> Expr {
		
	// }
}