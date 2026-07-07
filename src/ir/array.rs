//! Array type construction and initializer flattening.
//!
//! SysY array initializers follow C-like partial-initialization rules with a
//! subtle nesting semantics (spec `misc-app-ref/sysy-spec`, "常量定义"/"初值"):
//! a brace group aligns to the innermost dimension that its position is a
//! multiple of. This module turns nested initializer lists into a flat vector
//! of element expressions (or folded constants), padded with zeros.

use super::eval::eval;
use super::scope::{KoopaType, SymbolTable};
use crate::ast::{ConstExp, ConstInitVal, Exp, InitVal};

/// Build a Koopa array type from a list of dimension expressions (outermost
/// first), with `i32` as the element type. `[2][3]` becomes `[[i32, 3], 2]`.
pub fn build_array_type(
    dims: &[ConstExp],
    symbols: &SymbolTable,
) -> Result<KoopaType, String> {
    let mut lens = Vec::with_capacity(dims.len());
    for d in dims {
        let n = eval(d, symbols)?;
        if n < 0 {
            return Err("array dimension must be non-negative".to_string());
        }
        lens.push(n as usize);
    }
    // Build from the innermost dimension outward.
    let mut ty = KoopaType::Int;
    for &len in lens.iter().rev() {
        ty = KoopaType::Array(Box::new(ty), len);
    }
    Ok(ty)
}

/// A flattened initializer element: either a constant (known at compile time)
/// or a runtime expression (only valid for local variable initializers).
pub enum FlatElem<'a> {
    Const(i32),
    Exp(&'a Exp),
}

/// Flatten a constant initializer against an array type into `total` folded
/// `i32` values (zero-padded). Used for `const` arrays and global arrays.
pub fn flatten_const_init(
    init: &ConstInitVal,
    ty: &KoopaType,
    symbols: &SymbolTable,
) -> Result<Vec<i32>, String> {
    let dims = collect_dims(ty);
    let total = ty.flat_len();
    let mut out = vec![0i32; total];
    let mut pos = 0usize;
    match init {
        ConstInitVal::Exp(_) => {
            return Err("scalar initializer used for an array".to_string());
        }
        ConstInitVal::List(items) => {
            fill_const(items, &dims, symbols, &mut out, &mut pos)?;
        }
    }
    Ok(out)
}

/// Flatten a (possibly runtime) initializer against an array type, producing a
/// vector of [`FlatElem`] of length `ty.flat_len()`, zero-padded. Used for
/// local variable array initializers, whose elements may be arbitrary
/// expressions.
pub fn flatten_var_init<'a>(
    init: &'a InitVal,
    ty: &KoopaType,
    symbols: &SymbolTable,
) -> Result<Vec<FlatElem<'a>>, String> {
    let dims = collect_dims(ty);
    let total = ty.flat_len();
    let mut out: Vec<FlatElem<'a>> = (0..total).map(|_| FlatElem::Const(0)).collect();
    let mut pos = 0usize;
    match init {
        InitVal::Exp(_) => return Err("scalar initializer used for an array".to_string()),
        InitVal::List(items) => {
            fill_var(items, &dims, symbols, &mut out, &mut pos)?;
        }
    }
    Ok(out)
}

/// Collect the dimension sizes of an array type, outermost first.
fn collect_dims(ty: &KoopaType) -> Vec<usize> {
    let mut dims = Vec::new();
    let mut cur = ty;
    while let KoopaType::Array(base, len) = cur {
        dims.push(*len);
        cur = base;
    }
    dims
}

/// Size (in flat `i32` slots) of the sub-array spanned by dimensions
/// `dims[level..]`.
fn stride(dims: &[usize], level: usize) -> usize {
    dims[level..].iter().product()
}

/// Recursively fill a flat constant buffer from a nested initializer list.
///
/// `dims` are the dimensions at and below the current nesting level's array.
/// A nested brace group `{...}` at the current position starts one dimension
/// deeper, aligned to where `pos` currently sits.
fn fill_const(
    items: &[ConstInitVal],
    dims: &[usize],
    symbols: &SymbolTable,
    out: &mut [i32],
    pos: &mut usize,
) -> Result<(), String> {
    let base = *pos;
    let span = if dims.is_empty() { 1 } else { stride(dims, 0) };
    for item in items {
        match item {
            ConstInitVal::Exp(e) => {
                if *pos >= base + span {
                    return Err("too many initializer elements".to_string());
                }
                out[*pos] = eval(e, symbols)?;
                *pos += 1;
            }
            ConstInitVal::List(inner) => {
                // A nested list aligns to the sub-array whose size divides the
                // current offset. Determine how many leading dimensions to skip.
                let sub_dims = align_sub_dims(dims, *pos - base)?;
                fill_const(inner, sub_dims, symbols, out, pos)?;
            }
        }
    }
    // Advance to the end of this group (zero-padding the rest).
    *pos = base + span;
    Ok(())
}

/// Runtime-initializer analogue of [`fill_const`].
fn fill_var<'a>(
    items: &'a [InitVal],
    dims: &[usize],
    symbols: &SymbolTable,
    out: &mut [FlatElem<'a>],
    pos: &mut usize,
) -> Result<(), String> {
    let base = *pos;
    let span = if dims.is_empty() { 1 } else { stride(dims, 0) };
    for item in items {
        match item {
            InitVal::Exp(e) => {
                if *pos >= base + span {
                    return Err("too many initializer elements".to_string());
                }
                out[*pos] = FlatElem::Exp(e);
                *pos += 1;
            }
            InitVal::List(inner) => {
                let sub_dims = align_sub_dims(dims, *pos - base)?;
                fill_var(inner, sub_dims, symbols, out, pos)?;
            }
        }
    }
    *pos = base + span;
    Ok(())
}

/// Given the current dimensions and the local offset within the current array,
/// return the dimensions of the sub-array a nested brace group should fill.
///
/// Per the spec, the group aligns to the largest sub-array boundary that the
/// current offset lands on. Concretely, for offset `o` inside dimensions
/// `dims`, we descend one level and then keep descending while the offset is a
/// multiple of the inner stride but not of the current one.
fn align_sub_dims(dims: &[usize], offset: usize) -> Result<&[usize], String> {
    if dims.is_empty() {
        return Err("nested initializer for a scalar element".to_string());
    }
    // Start one dimension in.
    let mut level = 1usize;
    // The offset must be aligned to the stride at `level`; descend further while
    // it is aligned to deeper strides too, so that e.g. an initializer at a row
    // boundary fills exactly one row.
    while level < dims.len() {
        let s = stride(dims, level);
        if offset % s == 0 {
            break;
        }
        level += 1;
    }
    Ok(&dims[level..])
}

/// Render a flat constant vector as a Koopa aggregate initializer matching the
/// given array type, e.g. `{{1, 2}, {3, 4}}`, or `zeroinit` when all zero.
pub fn const_aggregate(values: &[i32], ty: &KoopaType) -> String {
    if values.iter().all(|&v| v == 0) {
        return "zeroinit".to_string();
    }
    render_aggregate(values, ty)
}

fn render_aggregate(values: &[i32], ty: &KoopaType) -> String {
    match ty {
        KoopaType::Int => values[0].to_string(),
        KoopaType::Array(base, len) => {
            let sub = base.flat_len();
            let parts: Vec<String> = (0..*len)
                .map(|i| render_aggregate(&values[i * sub..(i + 1) * sub], base))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
        KoopaType::Pointer(_) => values[0].to_string(),
    }
}
