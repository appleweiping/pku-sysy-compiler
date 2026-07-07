//! Koopa IR -> RISC-V assembly (RV32IM).
//!
//! The backend walks an in-memory `koopa::ir::Program` (parsed from the IR text
//! produced by the front end) and emits RV32IM assembly. Register allocation is
//! deliberately simple and robust: every instruction result and every `alloc`
//! lives in a stack slot, and values are loaded into scratch registers (`t0`,
//! `t1`, ...) only for the duration of a single instruction. This trades code
//! quality for correctness — exactly what the functional autotest rewards.
//!
//! Stack frame layout (per function, 16-byte aligned):
//!
//! ```text
//! high addr  | ...caller frame...       |
//!            | outgoing args (>8)       |  <- built per call
//!            | saved ra (if needed)     |
//!            | local slots / spills     |
//! low addr   | sp ->                    |
//! ```

mod frame;
mod func;

use koopa::ir::Program;

/// Emit RISC-V assembly text for a whole Koopa program.
pub fn generate(program: &Program) -> String {
    let mut asm = String::new();
    func::emit_program(program, &mut asm);
    asm
}
