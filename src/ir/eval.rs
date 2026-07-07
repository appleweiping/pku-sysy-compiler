//! Compile-time evaluation of constant expressions.
//!
//! SysY constants (array bounds, `const` initializers, global initializers)
//! must be foldable at compile time. This module walks an [`Exp`] and produces
//! an `i32`, resolving identifiers against the symbol table's `Const` entries.

use super::scope::{Symbol, SymbolTable};
use crate::ast::{BinaryOp, Exp, LVal, UnaryOp};

/// Evaluate `exp` to a constant `i32`, or return an error describing why it is
/// not a compile-time constant.
pub fn eval(exp: &Exp, symbols: &SymbolTable) -> Result<i32, String> {
    match exp {
        Exp::Number(n) => Ok(*n),
        Exp::LVal(lval) => eval_lval(lval, symbols),
        Exp::Unary(op, inner) => {
            let v = eval(inner, symbols)?;
            Ok(match op {
                UnaryOp::Pos => v,
                UnaryOp::Neg => v.wrapping_neg(),
                UnaryOp::Not => (v == 0) as i32,
            })
        }
        Exp::Binary(op, l, r) => eval_binary(*op, l, r, symbols),
        Exp::Call(name, _) => Err(format!(
            "call to `{name}` is not a compile-time constant expression"
        )),
    }
}

fn eval_lval(lval: &LVal, symbols: &SymbolTable) -> Result<i32, String> {
    if !lval.indices.is_empty() {
        return Err(format!(
            "`{}` is indexed in a constant context; only scalar constants fold",
            lval.ident
        ));
    }
    match symbols.lookup(&lval.ident) {
        Some(Symbol::Const(v)) => Ok(*v),
        Some(Symbol::Var { .. }) => Err(format!(
            "`{}` is a variable and cannot be used in a constant expression",
            lval.ident
        )),
        None => Err(format!("undefined identifier `{}`", lval.ident)),
    }
}

fn eval_binary(
    op: BinaryOp,
    l: &Exp,
    r: &Exp,
    symbols: &SymbolTable,
) -> Result<i32, String> {
    // Short-circuit operators still fold, but we evaluate both sides here since
    // constant expressions are side-effect free.
    let lv = eval(l, symbols)?;
    let rv = eval(r, symbols)?;
    Ok(match op {
        BinaryOp::Add => lv.wrapping_add(rv),
        BinaryOp::Sub => lv.wrapping_sub(rv),
        BinaryOp::Mul => lv.wrapping_mul(rv),
        BinaryOp::Div => {
            if rv == 0 {
                return Err("division by zero in constant expression".to_string());
            }
            lv.wrapping_div(rv)
        }
        BinaryOp::Mod => {
            if rv == 0 {
                return Err("modulo by zero in constant expression".to_string());
            }
            lv.wrapping_rem(rv)
        }
        BinaryOp::Lt => (lv < rv) as i32,
        BinaryOp::Gt => (lv > rv) as i32,
        BinaryOp::Le => (lv <= rv) as i32,
        BinaryOp::Ge => (lv >= rv) as i32,
        BinaryOp::Eq => (lv == rv) as i32,
        BinaryOp::Ne => (lv != rv) as i32,
        BinaryOp::And => ((lv != 0) && (rv != 0)) as i32,
        BinaryOp::Or => ((lv != 0) || (rv != 0)) as i32,
    })
}
