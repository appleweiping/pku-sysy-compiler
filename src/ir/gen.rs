//! The AST -> Koopa IR text lowering engine.

use super::array::{
    build_array_type, const_aggregate, flatten_const_init, flatten_var_init, FlatElem,
};
use super::eval::eval;
use super::scope::{FuncInfo, KoopaType, Symbol, SymbolTable};
use crate::ast::*;
use std::fmt::Write;

/// The set of SysY runtime library functions, with their Koopa declarations
/// and whether each returns `int`. Declarations are emitted lazily, only for
/// the functions a program actually calls.
const LIB_FUNCS: &[(&str, &str, bool)] = &[
    ("getint", "decl @getint(): i32", true),
    ("getch", "decl @getch(): i32", true),
    ("getarray", "decl @getarray(*i32): i32", true),
    ("putint", "decl @putint(i32)", false),
    ("putch", "decl @putch(i32)", false),
    ("putarray", "decl @putarray(i32, *i32)", false),
    ("starttime", "decl @starttime()", false),
    ("stoptime", "decl @stoptime()", false),
];

/// Lowering context for the program being generated.
pub struct Generator {
    /// Emitted text for global declarations (library decls + globals).
    globals: String,
    /// Emitted text for all function definitions.
    functions: String,
    /// Buffer for the body of the function currently being generated.
    body: String,
    symbols: SymbolTable,
    /// Monotonic counter for fresh temporary SSA-value names (`%N`).
    temp_id: u32,
    /// Monotonic counter for disambiguating user symbol names across scopes.
    name_id: u32,
    /// Which library functions have been referenced (so we emit their decls).
    used_libs: Vec<bool>,
    /// Whether the current basic block has already been terminated (by a
    /// branch/jump/return). Instructions after a terminator are dropped, which
    /// keeps the emitted IR well-formed.
    block_terminated: bool,
    /// Stack of (continue-target, break-target) labels for nested loops.
    loop_stack: Vec<(String, String)>,
    /// Return type of the function currently being generated.
    cur_returns_int: bool,
}

impl Generator {
    pub fn new() -> Self {
        Generator {
            globals: String::new(),
            functions: String::new(),
            body: String::new(),
            symbols: SymbolTable::new(),
            temp_id: 0,
            name_id: 0,
            used_libs: vec![false; LIB_FUNCS.len()],
            block_terminated: false,
            loop_stack: Vec::new(),
            cur_returns_int: false,
        }
    }

    /// Concatenate the emitted pieces into the final IR text.
    pub fn finish(self) -> String {
        let mut out = String::new();
        // Emit declarations of used library functions first.
        for (i, used) in self.used_libs.iter().enumerate() {
            if *used {
                out.push_str(LIB_FUNCS[i].1);
                out.push('\n');
            }
        }
        if self.used_libs.iter().any(|&u| u) {
            out.push('\n');
        }
        out.push_str(&self.globals);
        if !self.globals.is_empty() {
            out.push('\n');
        }
        out.push_str(&self.functions);
        out
    }

    // -- helpers ------------------------------------------------------------

    fn fresh_temp(&mut self) -> String {
        let t = format!("%{}", self.temp_id);
        self.temp_id += 1;
        t
    }

    fn fresh_name(&mut self, base: &str) -> String {
        let n = format!("{}_{}", base, self.name_id);
        self.name_id += 1;
        n
    }

    /// Append a line to the current function body, unless the current block is
    /// already terminated.
    fn emit(&mut self, line: &str) {
        if !self.block_terminated {
            self.body.push_str("  ");
            self.body.push_str(line);
            self.body.push('\n');
        }
    }

    /// Start a new basic block with the given label.
    fn emit_label(&mut self, label: &str) {
        writeln!(self.body, "{}:", label).unwrap();
        self.block_terminated = false;
    }

    /// Emit a terminator instruction and mark the block terminated.
    fn emit_terminator(&mut self, line: &str) {
        if !self.block_terminated {
            self.body.push_str("  ");
            self.body.push_str(line);
            self.body.push('\n');
            self.block_terminated = true;
        }
    }

    fn mark_lib_use(&mut self, name: &str) {
        if let Some(i) = LIB_FUNCS.iter().position(|f| f.0 == name) {
            self.used_libs[i] = true;
        }
    }

    // -- top level ----------------------------------------------------------

    pub fn gen_comp_unit(&mut self, unit: &CompUnit) -> Result<(), String> {
        // Pre-register library functions so calls resolve even without an
        // explicit declaration in the source.
        for (name, _, returns_int) in LIB_FUNCS {
            self.symbols.insert_func(
                name,
                FuncInfo {
                    returns_int: *returns_int,
                },
            );
        }
        for item in &unit.items {
            match item {
                GlobalItem::Decl(decl) => self.gen_global_decl(decl)?,
                GlobalItem::FuncDef(func) => self.gen_func_def(func)?,
            }
        }
        Ok(())
    }

    // -- global declarations ------------------------------------------------

    fn gen_global_decl(&mut self, decl: &Decl) -> Result<(), String> {
        match decl {
            Decl::Const(c) => self.gen_const_decl(c),
            Decl::Var(v) => self.gen_global_var_decl(v),
        }
    }

    fn gen_global_var_decl(&mut self, decl: &VarDecl) -> Result<(), String> {
        for def in &decl.defs {
            let koopa_name = format!("@{}", def.ident);
            if def.dims.is_empty() {
                // Scalar global.
                let init_str = match &def.init {
                    Some(InitVal::Exp(e)) => eval(e, &self.symbols)?.to_string(),
                    Some(InitVal::List(_)) => {
                        return Err(format!("`{}`: aggregate init for a scalar", def.ident))
                    }
                    None => "zeroinit".to_string(),
                };
                writeln!(self.globals, "global {} = alloc i32, {}", koopa_name, init_str)
                    .unwrap();
                self.symbols.insert(
                    &def.ident,
                    Symbol::Var {
                        koopa_name,
                        ty: KoopaType::Int,
                    },
                );
            } else {
                // Array global.
                let ty = build_array_type(&def.dims, &self.symbols)?;
                let init_str = match &def.init {
                    Some(InitVal::List(_)) => {
                        // Global array initializers must be constant.
                        let init = match &def.init {
                            Some(iv) => var_init_to_const(iv)?,
                            None => unreachable!(),
                        };
                        let values = flatten_const_init(&init, &ty, &self.symbols)?;
                        const_aggregate(&values, &ty)
                    }
                    Some(InitVal::Exp(_)) => {
                        return Err(format!("`{}`: scalar init for an array", def.ident))
                    }
                    None => "zeroinit".to_string(),
                };
                writeln!(
                    self.globals,
                    "global {} = alloc {}, {}",
                    koopa_name,
                    ty.to_ir(),
                    init_str
                )
                .unwrap();
                self.symbols
                    .insert(&def.ident, Symbol::Var { koopa_name, ty });
            }
        }
        Ok(())
    }

    fn gen_const_decl(&mut self, decl: &ConstDecl) -> Result<(), String> {
        for def in &decl.defs {
            if def.dims.is_empty() {
                // Scalar constant: fold and record.
                let v = match &def.init {
                    ConstInitVal::Exp(e) => eval(e, &self.symbols)?,
                    ConstInitVal::List(_) => {
                        return Err(format!("`{}`: aggregate init for a scalar const", def.ident))
                    }
                };
                self.symbols.insert(&def.ident, Symbol::Const(v));
            } else {
                // Constant array: materialise as read-only storage. Globally it
                // is a `global alloc`; locally, an `alloc` with element stores.
                let ty = build_array_type(&def.dims, &self.symbols)?;
                let values = flatten_const_init(&def.init, &ty, &self.symbols)?;
                if self.symbols.is_global_scope() {
                    let koopa_name = format!("@{}", def.ident);
                    writeln!(
                        self.globals,
                        "global {} = alloc {}, {}",
                        koopa_name,
                        ty.to_ir(),
                        const_aggregate(&values, &ty)
                    )
                    .unwrap();
                    self.symbols
                        .insert(&def.ident, Symbol::Var { koopa_name, ty });
                } else {
                    let koopa_name = format!("@{}", self.fresh_name(&def.ident));
                    self.emit(&format!("{} = alloc {}", koopa_name, ty.to_ir()));
                    self.store_const_array(&koopa_name, &values, &ty);
                    self.symbols
                        .insert(&def.ident, Symbol::Var { koopa_name, ty });
                }
            }
        }
        Ok(())
    }

    // -- functions ----------------------------------------------------------

    fn gen_func_def(&mut self, func: &FuncDef) -> Result<(), String> {
        let returns_int = func.func_type == FuncType::Int;
        self.symbols
            .insert_func(&func.ident, FuncInfo { returns_int });
        self.cur_returns_int = returns_int;

        // Build the parameter list and remember their Koopa types.
        let mut param_decls = Vec::new();
        let mut param_infos = Vec::new(); // (source ident, koopa param name, ty)
        for p in &func.params {
            let ty = self.param_type(p)?;
            let pname = format!("@{}", self.fresh_name(&format!("p_{}", p.ident)));
            param_decls.push(format!("{}: {}", pname, ty.to_ir()));
            param_infos.push((p.ident.clone(), pname, ty));
        }

        // Function header.
        let ret_suffix = if returns_int { ": i32" } else { "" };
        self.body.clear();
        self.temp_id = 0;
        self.block_terminated = false;
        writeln!(
            self.functions,
            "fun @{}({}){} {{",
            func.ident,
            param_decls.join(", "),
            ret_suffix
        )
        .unwrap();

        self.emit_label("%entry");
        self.symbols.push_scope();

        // Copy each parameter into a local alloc so it can be treated like any
        // other variable (assignable, addressable).
        for (ident, pname, ty) in &param_infos {
            let local = format!("@{}", self.fresh_name(ident));
            self.emit(&format!("{} = alloc {}", local, ty.to_ir()));
            self.emit(&format!("store {}, {}", pname, local));
            self.symbols.insert(
                ident,
                Symbol::Var {
                    koopa_name: local,
                    ty: ty.clone(),
                },
            );
        }

        self.gen_block(&func.block)?;

        // Ensure the final block has a terminator. SysY leaves the return value
        // of a fall-through path undefined; we return 0 / void to keep the IR
        // valid.
        if !self.block_terminated {
            if returns_int {
                self.emit_terminator("ret 0");
            } else {
                self.emit_terminator("ret");
            }
        }

        self.symbols.pop_scope();
        self.functions.push_str(&self.body);
        writeln!(self.functions, "}}\n").unwrap();
        Ok(())
    }

    /// Compute the Koopa type of a function parameter. Array parameters drop
    /// their first dimension and become a pointer to the remaining type.
    fn param_type(&self, p: &FuncFParam) -> Result<KoopaType, String> {
        match &p.dims {
            None => Ok(KoopaType::Int),
            Some(rest_dims) => {
                let inner = build_array_type(rest_dims, &self.symbols)?;
                Ok(KoopaType::Pointer(Box::new(inner)))
            }
        }
    }

    // -- blocks and statements ---------------------------------------------

    fn gen_block(&mut self, block: &Block) -> Result<(), String> {
        for item in &block.items {
            match item {
                BlockItem::Decl(decl) => self.gen_local_decl(decl)?,
                BlockItem::Stmt(stmt) => self.gen_stmt(stmt)?,
            }
        }
        Ok(())
    }

    fn gen_local_decl(&mut self, decl: &Decl) -> Result<(), String> {
        match decl {
            Decl::Const(c) => self.gen_const_decl(c),
            Decl::Var(v) => self.gen_local_var_decl(v),
        }
    }

    fn gen_local_var_decl(&mut self, decl: &VarDecl) -> Result<(), String> {
        for def in &decl.defs {
            if def.dims.is_empty() {
                // Scalar local.
                let koopa_name = format!("@{}", self.fresh_name(&def.ident));
                self.emit(&format!("{} = alloc i32", koopa_name));
                if let Some(InitVal::Exp(e)) = &def.init {
                    let val = self.gen_exp(e)?;
                    self.emit(&format!("store {}, {}", val, koopa_name));
                } else if def.init.is_some() {
                    return Err(format!("`{}`: aggregate init for a scalar", def.ident));
                }
                self.symbols.insert(
                    &def.ident,
                    Symbol::Var {
                        koopa_name,
                        ty: KoopaType::Int,
                    },
                );
            } else {
                // Array local.
                let ty = build_array_type(&def.dims, &self.symbols)?;
                let koopa_name = format!("@{}", self.fresh_name(&def.ident));
                self.emit(&format!("{} = alloc {}", koopa_name, ty.to_ir()));
                if let Some(init) = &def.init {
                    let flat = flatten_var_init(init, &ty, &self.symbols)?;
                    // Evaluate elements, then store each into its address.
                    let values = self.eval_flat_elems(&flat)?;
                    self.store_runtime_array(&koopa_name, &values, &ty);
                }
                self.symbols
                    .insert(&def.ident, Symbol::Var { koopa_name, ty });
            }
        }
        Ok(())
    }

    /// Evaluate flattened initializer elements into a vector of Koopa value
    /// operands (constants stay literal; expressions are lowered to temps).
    fn eval_flat_elems(&mut self, flat: &[FlatElem]) -> Result<Vec<String>, String> {
        let mut out = Vec::with_capacity(flat.len());
        for e in flat {
            match e {
                FlatElem::Const(c) => out.push(c.to_string()),
                FlatElem::Exp(exp) => out.push(self.gen_exp(exp)?),
            }
        }
        Ok(out)
    }

    fn gen_stmt(&mut self, stmt: &Stmt) -> Result<(), String> {
        match stmt {
            Stmt::Assign(lval, exp) => {
                let val = self.gen_exp(exp)?;
                let addr = self.gen_lval_addr(lval)?;
                self.emit(&format!("store {}, {}", val, addr));
                Ok(())
            }
            Stmt::Exp(Some(exp)) => {
                self.gen_exp(exp)?;
                Ok(())
            }
            Stmt::Exp(None) => Ok(()),
            Stmt::Block(block) => {
                self.symbols.push_scope();
                self.gen_block(block)?;
                self.symbols.pop_scope();
                Ok(())
            }
            Stmt::If(cond, then_stmt, else_stmt) => self.gen_if(cond, then_stmt, else_stmt),
            Stmt::While(cond, body) => self.gen_while(cond, body),
            Stmt::Break => {
                let target = self
                    .loop_stack
                    .last()
                    .map(|(_, brk)| brk.clone())
                    .ok_or("`break` outside of a loop")?;
                self.emit_terminator(&format!("jump {}", target));
                Ok(())
            }
            Stmt::Continue => {
                let target = self
                    .loop_stack
                    .last()
                    .map(|(cont, _)| cont.clone())
                    .ok_or("`continue` outside of a loop")?;
                self.emit_terminator(&format!("jump {}", target));
                Ok(())
            }
            Stmt::Return(exp) => {
                match exp {
                    Some(e) => {
                        let val = self.gen_exp(e)?;
                        self.emit_terminator(&format!("ret {}", val));
                    }
                    None => self.emit_terminator("ret"),
                }
                Ok(())
            }
        }
    }

    fn gen_if(
        &mut self,
        cond: &Exp,
        then_stmt: &Stmt,
        else_stmt: &Option<Box<Stmt>>,
    ) -> Result<(), String> {
        let then_label = format!("%{}", self.fresh_name("then"));
        let end_label = format!("%{}", self.fresh_name("if_end"));
        let else_label = if else_stmt.is_some() {
            format!("%{}", self.fresh_name("else"))
        } else {
            end_label.clone()
        };

        let cond_val = self.gen_exp(cond)?;
        self.emit_terminator(&format!(
            "br {}, {}, {}",
            cond_val, then_label, else_label
        ));

        self.emit_label(&then_label);
        self.gen_stmt(then_stmt)?;
        self.emit_terminator(&format!("jump {}", end_label));

        if let Some(else_stmt) = else_stmt {
            self.emit_label(&else_label);
            self.gen_stmt(else_stmt)?;
            self.emit_terminator(&format!("jump {}", end_label));
        }

        self.emit_label(&end_label);
        Ok(())
    }

    fn gen_while(&mut self, cond: &Exp, body: &Stmt) -> Result<(), String> {
        let entry_label = format!("%{}", self.fresh_name("while_entry"));
        let body_label = format!("%{}", self.fresh_name("while_body"));
        let end_label = format!("%{}", self.fresh_name("while_end"));

        self.emit_terminator(&format!("jump {}", entry_label));
        self.emit_label(&entry_label);
        let cond_val = self.gen_exp(cond)?;
        self.emit_terminator(&format!(
            "br {}, {}, {}",
            cond_val, body_label, end_label
        ));

        self.emit_label(&body_label);
        self.loop_stack
            .push((entry_label.clone(), end_label.clone()));
        self.gen_stmt(body)?;
        self.loop_stack.pop();
        self.emit_terminator(&format!("jump {}", entry_label));

        self.emit_label(&end_label);
        Ok(())
    }

    // -- expressions --------------------------------------------------------

    /// Lower an expression to a Koopa value operand (a `%temp`, a literal, or a
    /// param name).
    fn gen_exp(&mut self, exp: &Exp) -> Result<String, String> {
        match exp {
            Exp::Number(n) => Ok(n.to_string()),
            Exp::LVal(lval) => self.gen_lval_value(lval),
            Exp::Unary(op, inner) => self.gen_unary(*op, inner),
            Exp::Binary(op, l, r) => self.gen_binary(*op, l, r),
            Exp::Call(name, args) => self.gen_call(name, args),
        }
    }

    fn gen_unary(&mut self, op: UnaryOp, inner: &Exp) -> Result<String, String> {
        match op {
            UnaryOp::Pos => self.gen_exp(inner),
            UnaryOp::Neg => {
                let v = self.gen_exp(inner)?;
                let t = self.fresh_temp();
                self.emit(&format!("{} = sub 0, {}", t, v));
                Ok(t)
            }
            UnaryOp::Not => {
                let v = self.gen_exp(inner)?;
                let t = self.fresh_temp();
                self.emit(&format!("{} = eq {}, 0", t, v));
                Ok(t)
            }
        }
    }

    fn gen_binary(&mut self, op: BinaryOp, l: &Exp, r: &Exp) -> Result<String, String> {
        // Logical && / || use short-circuit evaluation with a temporary result
        // slot, matching C semantics.
        match op {
            BinaryOp::And => return self.gen_logical_and(l, r),
            BinaryOp::Or => return self.gen_logical_or(l, r),
            _ => {}
        }
        let lv = self.gen_exp(l)?;
        let rv = self.gen_exp(r)?;
        let t = self.fresh_temp();
        let ir_op = match op {
            BinaryOp::Add => "add",
            BinaryOp::Sub => "sub",
            BinaryOp::Mul => "mul",
            BinaryOp::Div => "div",
            BinaryOp::Mod => "mod",
            BinaryOp::Lt => "lt",
            BinaryOp::Gt => "gt",
            BinaryOp::Le => "le",
            BinaryOp::Ge => "ge",
            BinaryOp::Eq => "eq",
            BinaryOp::Ne => "ne",
            BinaryOp::And | BinaryOp::Or => unreachable!(),
        };
        self.emit(&format!("{} = {} {}, {}", t, ir_op, lv, rv));
        Ok(t)
    }

    /// `l && r`: if `l` is false, the result is 0 without evaluating `r`.
    fn gen_logical_and(&mut self, l: &Exp, r: &Exp) -> Result<String, String> {
        let result = format!("@{}", self.fresh_name("and_res"));
        self.emit(&format!("{} = alloc i32", result));
        let lv = self.gen_exp(l)?;
        let lb = self.fresh_temp();
        self.emit(&format!("{} = ne {}, 0", lb, lv));
        self.emit(&format!("store {}, {}", lb, result));

        let rhs_label = format!("%{}", self.fresh_name("and_rhs"));
        let end_label = format!("%{}", self.fresh_name("and_end"));
        self.emit_terminator(&format!("br {}, {}, {}", lb, rhs_label, end_label));

        self.emit_label(&rhs_label);
        let rv = self.gen_exp(r)?;
        let rb = self.fresh_temp();
        self.emit(&format!("{} = ne {}, 0", rb, rv));
        self.emit(&format!("store {}, {}", rb, result));
        self.emit_terminator(&format!("jump {}", end_label));

        self.emit_label(&end_label);
        let out = self.fresh_temp();
        self.emit(&format!("{} = load {}", out, result));
        Ok(out)
    }

    /// `l || r`: if `l` is true, the result is 1 without evaluating `r`.
    fn gen_logical_or(&mut self, l: &Exp, r: &Exp) -> Result<String, String> {
        let result = format!("@{}", self.fresh_name("or_res"));
        self.emit(&format!("{} = alloc i32", result));
        let lv = self.gen_exp(l)?;
        let lb = self.fresh_temp();
        self.emit(&format!("{} = ne {}, 0", lb, lv));
        self.emit(&format!("store {}, {}", lb, result));

        let rhs_label = format!("%{}", self.fresh_name("or_rhs"));
        let end_label = format!("%{}", self.fresh_name("or_end"));
        // If lb is true, skip rhs (jump to end); otherwise evaluate rhs.
        self.emit_terminator(&format!("br {}, {}, {}", lb, end_label, rhs_label));

        self.emit_label(&rhs_label);
        let rv = self.gen_exp(r)?;
        let rb = self.fresh_temp();
        self.emit(&format!("{} = ne {}, 0", rb, rv));
        self.emit(&format!("store {}, {}", rb, result));
        self.emit_terminator(&format!("jump {}", end_label));

        self.emit_label(&end_label);
        let out = self.fresh_temp();
        self.emit(&format!("{} = load {}", out, result));
        Ok(out)
    }

    fn gen_call(&mut self, name: &str, args: &[Exp]) -> Result<String, String> {
        let info = self
            .symbols
            .lookup_func(name)
            .ok_or_else(|| format!("call to undefined function `{name}`"))?
            .clone();
        self.mark_lib_use(name);

        let mut arg_vals = Vec::with_capacity(args.len());
        for a in args {
            arg_vals.push(self.gen_exp(a)?);
        }
        let arg_list = arg_vals.join(", ");
        if info.returns_int {
            let t = self.fresh_temp();
            self.emit(&format!("{} = call @{}({})", t, name, arg_list));
            Ok(t)
        } else {
            self.emit(&format!("call @{}({})", name, arg_list));
            // A void call produces no value; callers must not use it.
            Ok(String::new())
        }
    }

    // -- lvalues ------------------------------------------------------------

    /// Load the *value* of an lvalue. For a scalar, this is a `load`. For an
    /// array name used as a value (e.g. passed to a function), this decays to a
    /// pointer to its first element.
    fn gen_lval_value(&mut self, lval: &LVal) -> Result<String, String> {
        // A bare constant scalar folds to its literal.
        if lval.indices.is_empty() {
            if let Some(Symbol::Const(v)) = self.symbols.lookup(&lval.ident) {
                return Ok(v.to_string());
            }
        }
        let (addr, ty) = self.gen_lval_addr_typed(lval)?;
        match ty {
            KoopaType::Int => {
                let t = self.fresh_temp();
                self.emit(&format!("{} = load {}", t, addr));
                Ok(t)
            }
            // The lvalue refers to an array/sub-array: decay to a pointer to its
            // first element via `getelemptr ..., 0`.
            KoopaType::Array(..) => {
                let t = self.fresh_temp();
                self.emit(&format!("{} = getelemptr {}, 0", t, addr));
                Ok(t)
            }
            // The lvalue is already a pointer (array parameter partially
            // indexed); load or pass it as-is.
            KoopaType::Pointer(_) => Ok(addr),
        }
    }

    /// Compute the address of an assignable lvalue (must resolve to `i32`
    /// storage).
    fn gen_lval_addr(&mut self, lval: &LVal) -> Result<String, String> {
        let (addr, ty) = self.gen_lval_addr_typed(lval)?;
        match ty {
            KoopaType::Int => Ok(addr),
            _ => Err(format!(
                "`{}` does not name an assignable scalar location",
                lval.ident
            )),
        }
    }

    /// Compute the address of an lvalue together with the Koopa type of the
    /// value it points at. Handles scalars, array indexing, and array
    /// parameters (which are pointers, needing a `getptr` for the first index).
    fn gen_lval_addr_typed(&mut self, lval: &LVal) -> Result<(String, KoopaType), String> {
        let sym = self
            .symbols
            .lookup(&lval.ident)
            .ok_or_else(|| format!("undefined identifier `{}`", lval.ident))?
            .clone();

        let (base_name, base_ty) = match sym {
            Symbol::Var { koopa_name, ty } => (koopa_name, ty),
            Symbol::Const(_) => {
                return Err(format!(
                    "`{}` is a constant and has no address",
                    lval.ident
                ))
            }
        };

        // `base_name` always names the variable's *alloc* storage:
        //   * scalar `int`      -> alloc i32          (address type `*i32`)
        //   * array `[i32, n]`  -> alloc [i32, n]     (address type `*[i32, n]`)
        //   * array param `*T`  -> alloc *T           (address type `**T`)
        //
        // For a pointer-typed variable (an array parameter) the alloc holds the
        // pointer, so we must first `load` it to obtain the actual pointer value
        // before any pointer arithmetic. Scalars and arrays index their alloc
        // address directly.
        let mut cur_ptr = base_name;
        let mut cur_ty = base_ty.clone();
        let mut base_is_param_ptr = false;
        if let KoopaType::Pointer(_) = base_ty {
            let loaded = self.fresh_temp();
            self.emit(&format!("{} = load {}", loaded, cur_ptr));
            cur_ptr = loaded;
            base_is_param_ptr = true;
        }

        // No indices: the lvalue is the variable itself (its alloc, or the
        // loaded pointer for an array parameter).
        if lval.indices.is_empty() {
            return Ok((cur_ptr, cur_ty));
        }

        // Walk the indices, threading the current pointer and pointee type.
        for (i, index_exp) in lval.indices.iter().enumerate() {
            let idx = self.gen_exp(index_exp)?;
            match cur_ty {
                KoopaType::Array(elem, _len) => {
                    let t = self.fresh_temp();
                    self.emit(&format!("{} = getelemptr {}, {}", t, cur_ptr, idx));
                    cur_ptr = t;
                    cur_ty = *elem;
                }
                KoopaType::Pointer(elem) => {
                    // The first index of an array parameter steps over elements
                    // of the pointer with `getptr`; subsequent indices descend
                    // into the (array) element type with `getelemptr`.
                    let t = self.fresh_temp();
                    if i == 0 && base_is_param_ptr {
                        self.emit(&format!("{} = getptr {}, {}", t, cur_ptr, idx));
                    } else {
                        self.emit(&format!("{} = getelemptr {}, {}", t, cur_ptr, idx));
                    }
                    cur_ptr = t;
                    cur_ty = *elem;
                }
                KoopaType::Int => {
                    return Err(format!("too many indices on `{}`", lval.ident));
                }
            }
        }
        Ok((cur_ptr, cur_ty))
    }

    // -- array store helpers -----------------------------------------------

    /// Store a flat vector of constant values into a freshly-allocated local
    /// constant array by generating the appropriate `getelemptr`/`store`
    /// sequence.
    fn store_const_array(&mut self, base: &str, values: &[i32], ty: &KoopaType) {
        let value_strs: Vec<String> = values.iter().map(|v| v.to_string()).collect();
        self.store_flat(base, &value_strs, ty, 0);
    }

    /// Store runtime operand values into a local array (used for local variable
    /// array initializers whose elements may be expressions).
    fn store_runtime_array(&mut self, base: &str, values: &[String], ty: &KoopaType) {
        self.store_flat(base, values, ty, 0);
    }

    /// Recursively emit element stores for a flattened value vector. `base` is a
    /// pointer to an object of type `ty`; `offset` is the starting flat index
    /// into `values`.
    fn store_flat(&mut self, base: &str, values: &[String], ty: &KoopaType, offset: usize) {
        match ty {
            KoopaType::Int => {
                self.emit(&format!("store {}, {}", values[offset], base));
            }
            KoopaType::Array(elem, len) => {
                let sub = elem.flat_len();
                for i in 0..*len {
                    let t = self.fresh_temp();
                    self.emit(&format!("{} = getelemptr {}, {}", t, base, i));
                    self.store_flat(&t, values, elem, offset + i * sub);
                }
            }
            KoopaType::Pointer(_) => {
                self.emit(&format!("store {}, {}", values[offset], base));
            }
        }
    }
}

/// Convert a general variable initializer to a constant initializer, failing if
/// it contains non-constant expressions. Used for global array initializers.
fn var_init_to_const(init: &InitVal) -> Result<ConstInitVal, String> {
    match init {
        InitVal::Exp(e) => Ok(ConstInitVal::Exp(clone_exp(e))),
        InitVal::List(items) => {
            let mut out = Vec::with_capacity(items.len());
            for it in items {
                out.push(var_init_to_const(it)?);
            }
            Ok(ConstInitVal::List(out))
        }
    }
}

/// Deep-clone an expression tree. `Exp` is not `Clone` (to keep the AST light),
/// so this small helper rebuilds it where needed.
fn clone_exp(e: &Exp) -> Exp {
    match e {
        Exp::Number(n) => Exp::Number(*n),
        Exp::LVal(l) => Exp::LVal(LVal {
            ident: l.ident.clone(),
            indices: l.indices.iter().map(clone_exp).collect(),
        }),
        Exp::Unary(op, inner) => Exp::Unary(*op, Box::new(clone_exp(inner))),
        Exp::Binary(op, l, r) => {
            Exp::Binary(*op, Box::new(clone_exp(l)), Box::new(clone_exp(r)))
        }
        Exp::Call(name, args) => Exp::Call(name.clone(), args.iter().map(clone_exp).collect()),
    }
}
