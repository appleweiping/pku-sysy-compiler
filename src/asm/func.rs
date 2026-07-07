//! The core Koopa IR -> RV32IM emitter.

use super::frame::Frame;
use koopa::ir::entities::ValueData;
use koopa::ir::values::BinaryOp;
use koopa::ir::{BasicBlock, FunctionData, Program, TypeKind, Value, ValueKind};
use std::collections::HashMap;
use std::fmt::Write;

/// Emit assembly for the whole program: global data first, then every defined
/// function.
pub fn emit_program(program: &Program, asm: &mut String) {
    // Global allocations become `.data` objects.
    let mut globals: HashMap<Value, String> = HashMap::new();
    let mut data_section = String::new();
    for &value in program.inst_layout() {
        let data = program.borrow_value(value);
        if let ValueKind::GlobalAlloc(alloc) = data.kind() {
            let name = global_symbol(&data, value);
            emit_global(program, &name, alloc.init(), &mut data_section);
            globals.insert(value, name);
        }
    }
    if !data_section.is_empty() {
        asm.push_str("  .data\n");
        asm.push_str(&data_section);
        asm.push('\n');
    }

    asm.push_str("  .text\n");
    for &func in program.func_layout() {
        let func_data = program.func(func);
        // Skip declarations (library functions have no body).
        if func_data.layout().entry_bb().is_none() {
            continue;
        }
        emit_function(program, func_data, &globals, asm);
    }
}

/// Derive a clean global symbol name from a value's Koopa name (`@x` -> `x`).
fn global_symbol(data: &ValueData, value: Value) -> String {
    match data.name() {
        Some(n) => n.trim_start_matches('@').to_string(),
        None => format!("g{}", slot_id(value)),
    }
}

/// A stable-ish numeric id for a value, used only to name anonymous globals.
fn slot_id(value: Value) -> usize {
    // `Value` is opaque; use its debug form's hash-free fallback. Anonymous
    // globals do not occur in front-end output, so this is a safety net only.
    format!("{value:?}").len()
}

/// Emit a global object initializer into the `.data` section.
fn emit_global(program: &Program, name: &str, init: Value, out: &mut String) {
    writeln!(out, "  .globl {name}").unwrap();
    writeln!(out, "{name}:").unwrap();
    emit_init(program, init, out);
}

/// Recursively emit `.word`/`.zero` directives for a (possibly aggregate)
/// initializer.
fn emit_init(program: &Program, init: Value, out: &mut String) {
    let data = program.borrow_value(init);
    match data.kind() {
        ValueKind::Integer(i) => {
            writeln!(out, "  .word {}", i.value()).unwrap();
        }
        ValueKind::ZeroInit(_) => {
            writeln!(out, "  .zero {}", data.ty().size()).unwrap();
        }
        ValueKind::Aggregate(agg) => {
            for &elem in agg.elems() {
                emit_init(program, elem, out);
            }
        }
        _ => {
            // Globals only ever hold constant initializers.
            writeln!(out, "  .zero {}", data.ty().size()).unwrap();
        }
    }
}

/// State carried while emitting a single function body.
struct FuncEmitter<'p> {
    program: &'p Program,
    func: &'p FunctionData,
    frame: Frame,
    globals: &'p HashMap<Value, String>,
    /// Deterministic label names for basic blocks.
    bb_labels: HashMap<BasicBlock, String>,
    out: String,
}

fn emit_function(
    program: &Program,
    func: &FunctionData,
    globals: &HashMap<Value, String>,
    asm: &mut String,
) {
    let frame = Frame::plan(func);
    let name = func.name().trim_start_matches('@').to_string();

    // Assign a unique label to each basic block.
    let mut bb_labels = HashMap::new();
    for (i, (bb, _node)) in func.layout().bbs().iter().enumerate() {
        let label = format!(".L_{name}_{i}");
        bb_labels.insert(*bb, label);
    }

    let mut emitter = FuncEmitter {
        program,
        func,
        frame,
        globals,
        bb_labels,
        out: String::new(),
    };
    emitter.emit(&name);
    asm.push_str(&emitter.out);
}

impl<'p> FuncEmitter<'p> {
    fn emit(&mut self, name: &str) {
        writeln!(self.out, "  .globl {name}").unwrap();
        writeln!(self.out, "{name}:").unwrap();
        self.emit_prologue();

        let is_first = std::cell::Cell::new(true);
        // Emit each basic block. The entry block needs no leading label
        // (execution falls through from the prologue), but a label is harmless
        // and keeps intra-function branches uniform, so we label every block.
        let bbs: Vec<BasicBlock> = self.func.layout().bbs().iter().map(|(bb, _)| *bb).collect();
        for bb in bbs {
            let label = self.bb_labels[&bb].clone();
            // Skip the label line for the very first block to keep output tidy.
            if is_first.get() {
                is_first.set(false);
            } else {
                writeln!(self.out, "{label}:").unwrap();
            }
            let insts: Vec<Value> = {
                let node = self.func.layout().bbs().node(&bb).unwrap();
                node.insts().keys().copied().collect()
            };
            for inst in insts {
                self.emit_inst(inst);
            }
        }
    }

    fn emit_prologue(&mut self) {
        let size = self.frame.size;
        if size == 0 {
            return;
        }
        self.emit_sp_adjust(-size);
        if self.frame.saves_ra {
            let off = self.frame.ra_offset();
            self.store_reg_at("ra", off);
        }
    }

    /// Emit the epilogue and `ret`. Called at each `return`.
    fn emit_epilogue(&mut self) {
        let size = self.frame.size;
        if self.frame.saves_ra {
            let off = self.frame.ra_offset();
            self.load_reg_from("ra", off);
        }
        if size != 0 {
            self.emit_sp_adjust(size);
        }
        writeln!(self.out, "  ret").unwrap();
    }

    /// Adjust `sp` by `delta` bytes, materialising large immediates via `t0`.
    fn emit_sp_adjust(&mut self, delta: i32) {
        if fits_imm12(delta) {
            writeln!(self.out, "  addi sp, sp, {delta}").unwrap();
        } else {
            writeln!(self.out, "  li t0, {delta}").unwrap();
            writeln!(self.out, "  add sp, sp, t0").unwrap();
        }
    }

    /// Store register `reg` to `off(sp)`, handling large offsets.
    fn store_reg_at(&mut self, reg: &str, off: i32) {
        if fits_imm12(off) {
            writeln!(self.out, "  sw {reg}, {off}(sp)").unwrap();
        } else {
            writeln!(self.out, "  li t6, {off}").unwrap();
            writeln!(self.out, "  add t6, sp, t6").unwrap();
            writeln!(self.out, "  sw {reg}, 0(t6)").unwrap();
        }
    }

    /// Load `off(sp)` into register `reg`, handling large offsets.
    fn load_reg_from(&mut self, reg: &str, off: i32) {
        if fits_imm12(off) {
            writeln!(self.out, "  lw {reg}, {off}(sp)").unwrap();
        } else {
            writeln!(self.out, "  li t6, {off}").unwrap();
            writeln!(self.out, "  add t6, sp, t6").unwrap();
            writeln!(self.out, "  lw {reg}, 0(t6)").unwrap();
        }
    }

    // -- value materialisation ---------------------------------------------

    /// Load the value of `value` into register `reg`.
    ///
    /// Integers become `li`; anything with a stack slot is loaded from it;
    /// function arguments are read from `a0..a7` / the incoming stack area.
    fn load_value(&mut self, value: Value, reg: &str) {
        let data = self.func.dfg().value(value);
        match data.kind() {
            ValueKind::Integer(i) => {
                writeln!(self.out, "  li {reg}, {}", i.value()).unwrap();
            }
            ValueKind::FuncArgRef(arg) => {
                let idx = arg.index();
                if idx < 8 {
                    writeln!(self.out, "  mv {reg}, a{idx}").unwrap();
                } else {
                    // Incoming stack arg: located just above our frame.
                    let off = self.frame.size + ((idx - 8) as i32) * 4;
                    self.load_reg_from(reg, off);
                }
            }
            _ => {
                // Result value stored in its stack slot.
                let off = self.slot_off(value);
                self.load_reg_from(reg, off);
            }
        }
    }

    /// Store register `reg` into the stack slot of `value`.
    fn store_value(&mut self, value: Value, reg: &str) {
        let off = self.slot_off(value);
        self.store_reg_at(reg, off);
    }

    fn slot_off(&self, value: Value) -> i32 {
        *self
            .frame
            .offsets
            .get(&value)
            .expect("value has no stack slot")
    }

    // -- instructions -------------------------------------------------------

    fn emit_inst(&mut self, inst: Value) {
        let data = self.func.dfg().value(inst);
        match data.kind() {
            ValueKind::Alloc(_) => { /* storage reserved in the frame */ }
            ValueKind::Load(load) => {
                let src = load.src();
                self.emit_load(inst, src);
            }
            ValueKind::Store(store) => {
                let val = store.value();
                let dest = store.dest();
                self.emit_store(val, dest);
            }
            ValueKind::Binary(bin) => {
                let (op, lhs, rhs) = (bin.op(), bin.lhs(), bin.rhs());
                self.emit_binary(inst, op, lhs, rhs);
            }
            ValueKind::Branch(br) => {
                let cond = br.cond();
                let t = self.bb_labels[&br.true_bb()].clone();
                let f = self.bb_labels[&br.false_bb()].clone();
                self.load_value(cond, "t0");
                // Use bnez to the true target, then jump to false.
                writeln!(self.out, "  bnez t0, {t}").unwrap();
                writeln!(self.out, "  j {f}").unwrap();
            }
            ValueKind::Jump(jump) => {
                let target = self.bb_labels[&jump.target()].clone();
                writeln!(self.out, "  j {target}").unwrap();
            }
            ValueKind::Call(call) => {
                let callee = call.callee();
                let args: Vec<Value> = call.args().to_vec();
                self.emit_call(inst, callee, &args);
            }
            ValueKind::Return(ret) => {
                if let Some(v) = ret.value() {
                    self.load_value(v, "a0");
                }
                self.emit_epilogue();
            }
            ValueKind::GetPtr(gp) => {
                let src = gp.src();
                let index = gp.index();
                // getptr scales by the pointee element size.
                let elem_size = self.pointer_elem_size(src);
                self.emit_get_ptr(inst, src, index, elem_size, /*is_getelemptr=*/ false);
            }
            ValueKind::GetElemPtr(gep) => {
                let src = gep.src();
                let index = gep.index();
                // getelemptr scales by the element size of the pointed-to array.
                let elem_size = self.getelem_elem_size(src);
                self.emit_get_ptr(inst, src, index, elem_size, /*is_getelemptr=*/ true);
            }
            _ => {
                // FuncArgRef / constants never appear in the instruction layout.
            }
        }
    }

    /// `load dst = *src`: compute the source address into `t0`, dereference.
    fn emit_load(&mut self, dst: Value, src: Value) {
        self.load_address(src, "t0");
        writeln!(self.out, "  lw t0, 0(t0)").unwrap();
        self.store_value(dst, "t0");
    }

    /// `store value, dest`: load the value into `t0`, the address into `t1`.
    fn emit_store(&mut self, value: Value, dest: Value) {
        self.load_value(value, "t0");
        self.load_address(dest, "t1");
        writeln!(self.out, "  sw t0, 0(t1)").unwrap();
    }

    /// Compute, into `reg`, the *address* that a pointer value denotes.
    ///
    /// * A local `alloc` -> its stack slot address (`sp + off`).
    /// * A global alloc -> `la reg, <symbol>`.
    /// * A pointer produced by load/getptr/getelemptr/arg -> its value (the
    ///   pointer itself), read from wherever it lives.
    fn load_address(&mut self, ptr: Value, reg: &str) {
        // Global?
        if ptr.is_global() {
            if let Some(name) = self.globals.get(&ptr) {
                writeln!(self.out, "  la {reg}, {name}").unwrap();
                return;
            }
        }
        let data = self.func.dfg().value(ptr);
        match data.kind() {
            ValueKind::Alloc(_) => {
                let off = self.slot_off(ptr);
                self.addr_of_slot(reg, off);
            }
            _ => {
                // The pointer's value is stored in its slot (or a register for
                // args): load it as a plain value.
                self.load_value(ptr, reg);
            }
        }
    }

    /// Materialise the address `sp + off` into `reg`.
    fn addr_of_slot(&mut self, reg: &str, off: i32) {
        if fits_imm12(off) {
            writeln!(self.out, "  addi {reg}, sp, {off}").unwrap();
        } else {
            writeln!(self.out, "  li {reg}, {off}").unwrap();
            writeln!(self.out, "  add {reg}, sp, {reg}").unwrap();
        }
    }

    fn emit_binary(&mut self, dst: Value, op: BinaryOp, lhs: Value, rhs: Value) {
        self.load_value(lhs, "t0");
        self.load_value(rhs, "t1");
        match op {
            BinaryOp::Add => writeln!(self.out, "  add t0, t0, t1").unwrap(),
            BinaryOp::Sub => writeln!(self.out, "  sub t0, t0, t1").unwrap(),
            BinaryOp::Mul => writeln!(self.out, "  mul t0, t0, t1").unwrap(),
            BinaryOp::Div => writeln!(self.out, "  div t0, t0, t1").unwrap(),
            BinaryOp::Mod => writeln!(self.out, "  rem t0, t0, t1").unwrap(),
            BinaryOp::And => writeln!(self.out, "  and t0, t0, t1").unwrap(),
            BinaryOp::Or => writeln!(self.out, "  or t0, t0, t1").unwrap(),
            BinaryOp::Xor => writeln!(self.out, "  xor t0, t0, t1").unwrap(),
            BinaryOp::Shl => writeln!(self.out, "  sll t0, t0, t1").unwrap(),
            BinaryOp::Shr => writeln!(self.out, "  srl t0, t0, t1").unwrap(),
            BinaryOp::Sar => writeln!(self.out, "  sra t0, t0, t1").unwrap(),
            BinaryOp::Eq => {
                writeln!(self.out, "  xor t0, t0, t1").unwrap();
                writeln!(self.out, "  seqz t0, t0").unwrap();
            }
            BinaryOp::NotEq => {
                writeln!(self.out, "  xor t0, t0, t1").unwrap();
                writeln!(self.out, "  snez t0, t0").unwrap();
            }
            BinaryOp::Lt => writeln!(self.out, "  slt t0, t0, t1").unwrap(),
            BinaryOp::Gt => writeln!(self.out, "  slt t0, t1, t0").unwrap(),
            BinaryOp::Le => {
                // a <= b  <=>  !(b < a)
                writeln!(self.out, "  slt t0, t1, t0").unwrap();
                writeln!(self.out, "  seqz t0, t0").unwrap();
            }
            BinaryOp::Ge => {
                // a >= b  <=>  !(a < b)
                writeln!(self.out, "  slt t0, t0, t1").unwrap();
                writeln!(self.out, "  seqz t0, t0").unwrap();
            }
        }
        self.store_value(dst, "t0");
    }

    /// Emit a `getptr`/`getelemptr`: `dst = base + index * elem_size`.
    fn emit_get_ptr(
        &mut self,
        dst: Value,
        base: Value,
        index: Value,
        elem_size: i32,
        _is_getelemptr: bool,
    ) {
        self.load_address(base, "t0");
        self.load_value(index, "t1");
        // t1 = index * elem_size
        writeln!(self.out, "  li t2, {elem_size}").unwrap();
        writeln!(self.out, "  mul t1, t1, t2").unwrap();
        writeln!(self.out, "  add t0, t0, t1").unwrap();
        self.store_value(dst, "t0");
    }

    /// Element size (bytes) for a `getelemptr`: the source is a pointer to an
    /// array `[T, n]`; the result steps by `sizeof(T)`.
    fn getelem_elem_size(&self, src: Value) -> i32 {
        let ty = self.value_type(src);
        if let TypeKind::Pointer(inner) = ty.kind() {
            if let TypeKind::Array(elem, _) = inner.kind() {
                return elem.size() as i32;
            }
            // Pointer to a scalar decayed array element.
            return inner.size() as i32;
        }
        4
    }

    /// Element size (bytes) for a `getptr`: the source is a pointer to `T`; the
    /// result steps by `sizeof(T)`.
    fn pointer_elem_size(&self, src: Value) -> i32 {
        let ty = self.value_type(src);
        if let TypeKind::Pointer(inner) = ty.kind() {
            return inner.size() as i32;
        }
        4
    }

    /// Obtain the Koopa type of a value (from the function DFG, or the global
    /// program for global values).
    fn value_type(&self, value: Value) -> koopa::ir::Type {
        if value.is_global() {
            self.program.borrow_value(value).ty().clone()
        } else {
            self.func.dfg().value(value).ty().clone()
        }
    }

    fn emit_call(&mut self, dst: Value, callee: koopa::ir::Function, args: &[Value]) {
        // Place arguments: first 8 in a0..a7, the rest on the stack (bottom of
        // our frame, at 0(sp), 4(sp), ...).
        for (i, &arg) in args.iter().enumerate() {
            if i < 8 {
                self.load_value(arg, &format!("a{i}"));
            } else {
                self.load_value(arg, "t0");
                let off = ((i - 8) as i32) * 4;
                self.store_reg_at("t0", off);
            }
        }
        let name = self
            .program
            .func(callee)
            .name()
            .trim_start_matches('@')
            .to_string();
        writeln!(self.out, "  call {name}").unwrap();
        // Capture the return value if this call produces one.
        let data = self.func.dfg().value(dst);
        if !data.ty().is_unit() {
            self.store_value(dst, "a0");
        }
    }
}

/// Whether an immediate fits in a signed 12-bit field (RISC-V I-type range).
fn fits_imm12(v: i32) -> bool {
    (-2048..=2047).contains(&v)
}
