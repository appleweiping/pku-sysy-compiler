//! Scoped symbol table for IR generation.

use std::collections::HashMap;

/// What a name resolves to inside a scope.
#[derive(Debug, Clone)]
pub enum Symbol {
    /// A compile-time constant scalar with its folded value.
    Const(i32),
    /// A variable or array. `koopa_name` is the IR symbol that names the
    /// *pointer* to its storage (e.g. `@x` or `%x_1`). `ty` is the Koopa type
    /// of the pointee (`i32`, `[i32, 3]`, `*i32`, ...).
    Var { koopa_name: String, ty: KoopaType },
}

/// A structural Koopa type, sufficient for the SysY subset (integers, nested
/// arrays and pointers to them).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KoopaType {
    Int,
    Array(Box<KoopaType>, usize),
    Pointer(Box<KoopaType>),
}

impl KoopaType {
    /// Render the type in Koopa IR textual syntax, e.g. `[[i32, 3], 2]`.
    pub fn to_ir(&self) -> String {
        match self {
            KoopaType::Int => "i32".to_string(),
            KoopaType::Array(base, len) => format!("[{}, {}]", base.to_ir(), len),
            KoopaType::Pointer(base) => format!("*{}", base.to_ir()),
        }
    }

    /// Number of `i32` slots this type occupies when fully flattened. Used for
    /// aggregate initializer generation.
    pub fn flat_len(&self) -> usize {
        match self {
            KoopaType::Int => 1,
            KoopaType::Array(base, len) => base.flat_len() * len,
            KoopaType::Pointer(_) => 1,
        }
    }
}

/// A signature entry for a declared/defined function.
#[derive(Debug, Clone)]
pub struct FuncInfo {
    /// Whether the function returns `int` (`true`) or `void` (`false`).
    pub returns_int: bool,
}

/// The scoped symbol table. Scope 0 is the global scope; nested blocks push and
/// pop inner scopes. Functions live in a single flat map since SysY forbids
/// nested function definitions.
pub struct SymbolTable {
    scopes: Vec<HashMap<String, Symbol>>,
    funcs: HashMap<String, FuncInfo>,
}

impl SymbolTable {
    pub fn new() -> Self {
        SymbolTable {
            scopes: vec![HashMap::new()],
            funcs: HashMap::new(),
        }
    }

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    pub fn is_global_scope(&self) -> bool {
        self.scopes.len() == 1
    }

    /// Insert a symbol into the innermost scope.
    pub fn insert(&mut self, name: &str, sym: Symbol) {
        self.scopes
            .last_mut()
            .unwrap()
            .insert(name.to_string(), sym);
    }

    /// Look up a symbol, searching from the innermost scope outwards.
    pub fn lookup(&self, name: &str) -> Option<&Symbol> {
        for scope in self.scopes.iter().rev() {
            if let Some(sym) = scope.get(name) {
                return Some(sym);
            }
        }
        None
    }

    pub fn insert_func(&mut self, name: &str, info: FuncInfo) {
        self.funcs.insert(name.to_string(), info);
    }

    pub fn lookup_func(&self, name: &str) -> Option<&FuncInfo> {
        self.funcs.get(name)
    }
}
