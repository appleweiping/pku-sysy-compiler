//! AST -> Koopa IR (textual form).
//!
//! We emit Koopa IR as text rather than building it with the `koopa` crate's
//! in-memory builder. Text generation keeps the lowering logic explicit and
//! easy to audit, and the resulting IR is re-parsed by the RISC-V backend via
//! the `koopa` crate, which also acts as a full type/consistency check.
//!
//! The module is split into:
//!
//! * [`scope`] — the scoped symbol table and value representation,
//! * [`eval`] — compile-time evaluation of constant expressions,
//! * [`array`] — array type/initializer flattening,
//! * [`gen`] — the actual statement/expression lowering.

mod array;
mod eval;
mod gen;
mod scope;

use crate::ast::CompUnit;
use gen::Generator;

/// Lower a whole compilation unit to a Koopa IR program in text form.
///
/// Returns the IR text on success, or a human-readable diagnostic on a
/// semantic error (e.g. a non-constant array bound or an undefined symbol).
pub fn generate(comp_unit: &CompUnit) -> Result<String, String> {
    let mut generator = Generator::new();
    generator.gen_comp_unit(comp_unit)?;
    Ok(generator.finish())
}
