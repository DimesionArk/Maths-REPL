use super::Expr;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Function {
	pub name: (char, Option<usize>),
	pub params: Vec<char>,
	pub equation: Expr,
}

impl Function {
	// pub fn create_func(params: Vec<String>, expr: &mut Expr) -> impl Fn(Vec<Expr>) -> () {
	// 	let mut param_swaps: Vec<Vec<&mut Expr>> = Vec::with_capacity(params.len());
	// 	Self::replace_vars(expr, &params, &mut param_swaps);

	// 	let closure = move |exprs: Vec<Expr>| -> () {
	// 		if exprs.len() != params.len() {
	// 			return;
	// 		}

	// 		for i in 0..exprs.len() {
	// 			for r in param_swaps[i] {
	// 				r = &mut *exprs.index(i);
	// 			}
	// 		}
	// 	};
	// 	closure
	// }

	// pub fn replace_vars<'a>(expr: &'a mut Expr, params: &Vec<String>, builder: Vec<>) {
	// 	match expr {
	// 		Expr::VarRef(name) => {
	// 			for index in 0..params.len() {
	// 				if *name == params[index] {

	// 					return;
	// 				}
	// 			}
	// 		},
	// 		Expr::FuncCall(_, parameters) => {
	// 			for param in parameters {
	// 				Self::replace_vars(param, params, replacement);
	// 			}
	// 		},
	// 		Expr::Add(lhs, rhs)
	// 		| Expr::Sub(lhs, rhs)
	// 		| Expr::Mul(lhs, rhs)
	// 		| Expr::Div(lhs, rhs)
	// 		| Expr::Power(lhs, rhs)
	// 		| Expr::Root(lhs, rhs)
	// 		| Expr::Log(lhs, rhs) => {
	// 			Self::replace_vars(lhs, params, replacement);
	// 			Self::replace_vars(rhs, params, replacement);
	// 		},
	// 		Expr::Unary(expr)
	// 		| Expr::Sine(expr)
	// 		| Expr::Cosine(expr)
	// 		| Expr::Tangent(expr)
	// 		| Expr::ArcSine(expr)
	// 		| Expr::ArcCosine(expr)
	// 		| Expr::ArcTangent(expr)
	// 		| Expr::Factorial(expr)
	// 		| Expr::Primary(expr) => Self::replace_vars(expr, params, replacement),
	// 		_ => (),
	// 	};
	// }
}
