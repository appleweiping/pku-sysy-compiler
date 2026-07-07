//! Per-function stack frame planning.
//!
//! Before emitting a function body we scan it once to decide the frame size and
//! assign a stack slot (offset from `sp`) to every value that needs storage:
//! instruction results and local `alloc`s. Function-call arguments beyond the
//! eighth are passed on the stack, so the frame reserves an outgoing-argument
//! area sized for the widest call.

use koopa::ir::entities::ValueData;
use koopa::ir::{FunctionData, TypeKind, Value, ValueKind};
use std::collections::HashMap;

/// The computed frame for one function.
pub struct Frame {
    /// Total frame size in bytes (16-byte aligned).
    pub size: i32,
    /// Whether `ra` must be saved (true if the function makes any call).
    pub saves_ra: bool,
    /// Byte offset (from `sp`) of each value's stack slot.
    pub offsets: HashMap<Value, i32>,
}

impl Frame {
    /// Plan the frame for `func`.
    pub fn plan(func: &FunctionData) -> Frame {
        let mut saves_ra = false;
        let mut max_call_args = 0usize;

        // First pass: detect calls and the largest outgoing-argument count.
        for (_bb, node) in func.layout().bbs().iter() {
            for inst in node.insts().keys() {
                let data = func.dfg().value(*inst);
                if let ValueKind::Call(call) = data.kind() {
                    saves_ra = true;
                    max_call_args = max_call_args.max(call.args().len());
                }
            }
        }

        // Outgoing stack argument area (args 9..) sits at the bottom of the
        // frame so a callee reads them just above its own frame.
        let stack_arg_words = max_call_args.saturating_sub(8);
        let stack_arg_bytes = (stack_arg_words * 4) as i32;

        // Second pass: assign slots above the outgoing-arg area.
        let mut offsets = HashMap::new();
        let mut cursor = stack_arg_bytes;
        for (_bb, node) in func.layout().bbs().iter() {
            for inst in node.insts().keys() {
                let data = func.dfg().value(*inst);
                let slot = slot_size(data);
                if slot > 0 {
                    offsets.insert(*inst, cursor);
                    cursor += slot;
                }
            }
        }

        // Reserve space for saved `ra` at the top of the frame.
        let ra_bytes = if saves_ra { 4 } else { 0 };
        let raw = cursor + ra_bytes;
        let size = align16(raw.max(0));

        Frame {
            size,
            saves_ra,
            offsets,
        }
    }

    /// Byte offset of the saved-`ra` slot (only valid when `saves_ra`).
    pub fn ra_offset(&self) -> i32 {
        self.size - 4
    }
}

/// Number of bytes of stack storage a value needs.
///
/// * A local `alloc` needs storage for the *pointee* it allocates.
/// * Any other instruction that produces a non-unit value needs 4 bytes for its
///   result (a pointer or an `i32`).
/// * Instructions with unit type (`store`, `br`, `jump`, `ret`, void `call`)
///   need nothing.
fn slot_size(data: &ValueData) -> i32 {
    match data.kind() {
        ValueKind::Alloc(_) => {
            // The alloc's own type is a pointer to the allocated object; the
            // storage size is the pointee's size.
            if let TypeKind::Pointer(base) = data.ty().kind() {
                base.size() as i32
            } else {
                4
            }
        }
        _ => {
            if data.ty().is_unit() {
                0
            } else {
                4
            }
        }
    }
}

fn align16(n: i32) -> i32 {
    (n + 15) & !15
}
