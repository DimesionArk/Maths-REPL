use std::{hint::unreachable_unchecked, str::Chars};

use super::{CONFIG, Error, Function};
use serde::{Deserialize, Serialize};
use std::ops;

pub type ExprResult = Result<Expr, Error>;
pub type ASTResult = Result<(), Error>;

macro_rules! reduce_term {
	($self:expr, $lhs:expr, $rhs:expr, [$a:ident, $b:ident -> $e:expr]) => {{
		let lhs: Expr = $lhs.reduce()?;
		let rhs: Expr = $rhs.reduce()?;
		if let Expr::Literal(_, _) | Expr::Unary(_) = lhs {
			reduce_term!(@repeat $self, lhs, rhs, [$a, $b -> $e]);
		} else if let Expr::Literal(_, _) | Expr::Unary(_) = rhs {
			reduce_term!(@repeat $self, rhs, lhs, [$b, $a -> $e]);
		} else {
			let $a = lhs;
			let $b = rhs;
			$self = $e;
		}
		return Ok($self);
	}};
	(@repeat $self:expr, $expr1:expr, $expr2:expr, [$a:ident, $b:ident -> $e:expr]) => {
		let $a: Expr = $expr1;
		match $expr2 {
			Expr::Add(ref lhs, ref rhs) => {
				$self = if let Expr::Literal(_, _) | Expr::Unary(_) = **lhs {
					let $b: Expr = *lhs.clone();
					Expr::Add(Box::new($e), rhs.clone())
				} else if let Expr::Literal(_, _) | Expr::Unary(_) = **rhs {
					let $b = *rhs.clone();
					Expr::Add(lhs.clone(), Box::new($e))
				} else {
					let $b: Expr = $expr2;
					$e
				}
			},
			Expr::Sub(ref lhs, ref rhs) => {
				$self = if let Expr::Literal(_, _) | Expr::Unary(_) = **lhs {
					let $b: Expr = *lhs.clone();
					Expr::Sub(Box::new($e), rhs.clone())
				} else if let Expr::Literal(_, _) | Expr::Unary(_) = **rhs {
					let $b: Expr = Expr::Unary(rhs.clone());
					Expr::Sub(lhs.clone(), Box::new($e))
				} else {
					let $b: Expr = $expr2;
					$e
				}
			},
			_ =>{
				let $b = $expr2.clone();
				$self = $e;
			},
		}
	};
}

macro_rules! reduce_factor {
	() => {};
}

macro_rules! parse_side {
	(@left $lhs:expr, $rhs:expr, $type:path, ($unary:ident, $non_unary:ident -> $if_unary:expr)) => {
		match $lhs {
			Expr::Literal(val, shift) => (val, shift),
			Expr::Unary(expr) => {
				let $unary = *expr;
				let $non_unary = $rhs;
				$if_unary;
			},
			_ => return $type(Box::new($lhs), Box::new($rhs)),
		}
	};
	(@right $lhs:expr, $rhs:expr, $type:path, ($unary:ident, $non_unary:ident -> $if_unary:expr)) => {
		match $rhs {
			Expr::Literal(val, shift) => (val, shift),
			Expr::Unary(expr) => {
				let $unary = *expr;
				let $non_unary = $lhs;
				let res = $if_unary;
				#[allow(unreachable_code)]
				res
			},
			_ => return $type(Box::new($lhs), Box::new($rhs)),
		}
	};
}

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

pub fn parse_indentifier(name: &str) -> (char, Option<usize>) {
	(
		name.chars().nth(0).unwrap(),
		if name.len() == 1 {
			None
		} else {
			Some(name[1..].parse::<usize>().unwrap())
		},
	)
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
	Factorial(Box<Self>),
	FuncCall(Box<Function>, Vec<Self>),
	Literal(u128, i128),
	VarRef(char, Option<usize>),
	EulersNumber,
	Pi,
	ImaginaryNumber,
	Equals(Box<Self>, Box<Self>),
	GreaterThan(Box<Self>, Box<Self>),
	LessThan(Box<Self>, Box<Self>),
}

impl ops::Add for Expr {
	type Output = Expr;

	fn add(self, rhs: Self) -> Self::Output {
		let mut lhs_vals: (u128, i128) =
			parse_side!(@left self, rhs, Expr::Add, (a, b -> return b - a));
		let mut rhs_vals: (u128, i128) =
			parse_side!(@right self, rhs, Expr::Add, (a, b -> return a - b));
		normalise_shifter(&mut lhs_vals, &mut rhs_vals);

		Self::Literal(lhs_vals.0 + rhs_vals.0, lhs_vals.1)
	}
}

impl ops::Add for Box<Expr> {
	type Output = Expr;

	fn add(self, rhs: Self) -> Self::Output {
		*self + *rhs
	}
}

impl ops::Sub for Expr {
	type Output = Expr;

	fn sub(self, rhs: Self) -> Self::Output {
		let mut lhs_vals: (u128, i128) =
			parse_side!(@left self, rhs, Expr::Sub, (a, b -> return Expr::Unary(Box::new(b + a))));
		let mut rhs_vals: (u128, i128) =
			parse_side!(@right self, rhs, Expr::Sub, (a, b -> return a + b));
		normalise_shifter(&mut lhs_vals, &mut rhs_vals);

		Self::Literal(lhs_vals.0 + rhs_vals.0, lhs_vals.1)
	}
}

impl ops::Sub for Box<Expr> {
	type Output = Expr;

	fn sub(self, rhs: Self) -> Self::Output {
		*self - *rhs
	}
}

impl ops::Mul for Expr {
	type Output = Expr;

	fn mul(self, rhs: Self) -> Self::Output {
		let lhs_vals: (u128, i128) =
			parse_side!(@left self, rhs, Expr::Mul, (a, b -> return Expr::Unary(Box::new(b * a))));
		let rhs_vals: (u128, i128) =
			parse_side!(@right self, rhs, Expr::Mul, (a, b -> return Expr::Unary(Box::new(b * a))));

		// Add a check for overflow

		Self::Literal(lhs_vals.0 * rhs_vals.0, lhs_vals.1 + rhs_vals.1)
	}
}

impl ops::Div for Expr {
	type Output = Expr;

	fn div(self, rhs: Self) -> Self::Output {
		let lhs_vals: (u128, i128) =
			parse_side!(@left self, rhs, Expr::Div, (a, b -> return Expr::Unary(Box::new(b / a))));
		let rhs_vals: (u128, i128) =
			parse_side!(@right self, rhs, Expr::Mul, (a, b -> return Expr::Unary(Box::new(b * a))));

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
		let mut unary: bool = false;
		let lhs_vals: (u128, i128) =
			parse_side!(@left self, rhs, Expr::Power, (a, b -> unreachable!("{:?}, {:?}", a, b)));
		let rhs_vals: (u128, i128) = parse_side!(@right self.clone(), rhs.clone(), Expr::Power, (a, b -> {
			let Expr::Literal(val, shift) = b else {
				return Expr::Power(Box::new(a), Box::new(Expr::Unary(Box::new(b))));
			};
			unary = true;
			(val, shift)
		}));

		if rhs_vals.1 < 0 {
			return Expr::Root(Box::new(rhs), Box::new(self));
		}

		// must turn into u32 as valuse higher than that would cause an overflow
		let Ok(shift_num) = rhs_vals.1.try_into() else {
			return Expr::Power(Box::new(self), Box::new(rhs));
		};
		let shift_num: u32 = u32::pow(10, shift_num);

		let val: u128;
		let shifter: i128;
		if unary {
			let s: i128;
			val = {
				let expr: Expr = Expr::Literal(1, 0) / Expr::Literal(lhs_vals.0, 0).pow(rhs);
				let Expr::Literal(val, shift) = expr else {
					return expr;
				};
				s = shift;
				val
			};
			shifter = lhs_vals.1 * -(rhs_vals.0 as i128) * shift_num as i128 + s;
		} else {
			let Ok(pow) = (rhs_vals.0 * shift_num as u128).try_into() else {
				return Expr::Power(Box::new(self), Box::new(rhs));
			};

			val = lhs_vals.0.pow(pow);
			shifter = lhs_vals.1.pow(pow);
		};

		Self::Literal(val, shifter)
	}

	pub fn reduce(mut self) -> ExprResult {
		match self {
			Self::Add(lhs, rhs) => reduce_term!(self, lhs, rhs, [a, b -> a + b]),
			Self::Sub(lhs, rhs) => reduce_term!(self, lhs, rhs, [a, b -> a - b]),
			Self::Mul(lhs, rhs) => self = lhs.reduce()? * rhs.reduce()?,
			Self::Div(lhs, rhs) => self = lhs.reduce()? / rhs.reduce()?,
			Self::Power(lhs, rhs) => self = lhs.reduce()?.pow(rhs.reduce()?),
			Self::Unary(expr) => self = expr.reduce()?,
			Self::FuncCall(_, _) => self = self.reduce_function()?,
			// Self::Root(base, expr) => (),
			// Self::Log(base, expr) => (),
			// Self::Sine(expr) => (),
			// Self::Cosine(expr) => (),
			// Self::Tangent(expr) => (),
			// Self::ArcSine(expr) => (),
			// Self::ArcCosine(expr) => (),
			// Self::ArcTangent(expr) => (),
			Self::Abs(expr) | Self::Factorial(expr) => self = expr.reduce()?,
			// true checks to be added
			Self::Equals(lhs, rhs) => {
				self = Expr::Equals(Box::new(lhs.reduce()?), Box::new(rhs.reduce()?))
			},
			Self::GreaterThan(lhs, rhs) => {
				self = Expr::GreaterThan(Box::new(lhs.reduce()?), Box::new(rhs.reduce()?))
			},
			Self::LessThan(lhs, rhs) => {
				self = Expr::LessThan(Box::new(lhs.reduce()?), Box::new(rhs.reduce()?))
			},
			// Self::Literal(_, _)
			// | Self::VarRef(_, _)
			// | Self::Pi
			// | Self::EulersNumber
			// | Self::ImaginaryNumber => (),
			_ => (),
		};
		Ok(self)
	}

	fn reduce_function(&mut self) -> ExprResult {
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
			for i in 0..params.len() {
				params[i] = params[i].clone().reduce()?;
			}
			// return Ok(self);
		}

		let mut equation: Expr = func.equation.clone();

		equation.replace_vars(&func.params, &params)?;
		Ok(equation.reduce()?)
	}

	pub fn replace_vars<'a>(&mut self, param_names: &Vec<char>, params: &Vec<Expr>) -> ASTResult {
		match self {
			Expr::Add(lhs, rhs)
			| Expr::Sub(lhs, rhs)
			| Expr::Mul(lhs, rhs)
			| Expr::Div(lhs, rhs)
			| Expr::Power(lhs, rhs)
			| Expr::Root(lhs, rhs)
			| Expr::Log(lhs, rhs) => {
				lhs.replace_vars(param_names, params)?;
				rhs.replace_vars(param_names, params)?;
			},
			Expr::Unary(expr)
			| Expr::Sine(expr)
			| Expr::Cosine(expr)
			| Expr::Tangent(expr)
			| Expr::ArcSine(expr)
			| Expr::ArcCosine(expr)
			| Expr::ArcTangent(expr)
			| Expr::Factorial(expr) => expr.replace_vars(param_names, params)?,
			Expr::VarRef(name, num) => {
				let None = num else {
					return Ok(());
				};

				for index in 0..param_names.len() {
					if *name == param_names[index] {
						*self = params[index].clone();
						return Ok(());
					}
				}
			},
			Expr::FuncCall(_, _) => *self = self.clone().reduce_function()?,
			_ => (),
		};
		return Ok(());
	}

	// fn reduce_equals_expr(self) -> Expr {

	// }
}
