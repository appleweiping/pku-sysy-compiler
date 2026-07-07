//! Entry point for the SysY compiler.
//!
//! The compiler accepts the command line required by the PKU compiler practice
//! online judge:
//!
//! ```text
//! compiler <mode> <input> -o <output>
//! ```
//!
//! where `<mode>` is `-koopa` (emit Koopa IR), `-riscv` or `-perf` (emit
//! RISC-V assembly). The pipeline is:
//!
//! 1. Parse the SysY source into an AST (`sysy.lalrpop` + `ast`).
//! 2. Lower the AST to a Koopa IR program in text form (`ir`).
//! 3. For the RISC-V modes, re-parse that IR with the `koopa` crate and walk
//!    the in-memory program to emit RISC-V assembly (`asm`).

mod asm;
mod ast;
mod ir;

use koopa::front::Driver;
use lalrpop_util::lalrpop_mod;
use std::env;
use std::fmt;
use std::fs;
use std::process;

lalrpop_mod!(sysy);

/// A top-level error with a human-readable message.
#[derive(Debug)]
enum CompilerError {
    Usage,
    Io(String),
    Parse(String),
    Ir(String),
    KoopaParse(String),
}

impl fmt::Display for CompilerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompilerError::Usage => write!(
                f,
                "usage: compiler <-koopa|-riscv|-perf> <input> -o <output>"
            ),
            CompilerError::Io(m) => write!(f, "I/O error: {m}"),
            CompilerError::Parse(m) => write!(f, "parse error: {m}"),
            CompilerError::Ir(m) => write!(f, "IR generation error: {m}"),
            CompilerError::KoopaParse(m) => write!(f, "internal Koopa IR error: {m}"),
        }
    }
}

/// The requested output mode.
enum Mode {
    Koopa,
    Riscv,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        process::exit(1);
    }
}

fn run() -> Result<(), CompilerError> {
    let args: Vec<String> = env::args().collect();
    // Expected: compiler <mode> <input> -o <output>
    if args.len() != 5 || args[3] != "-o" {
        return Err(CompilerError::Usage);
    }
    let mode = match args[1].as_str() {
        "-koopa" => Mode::Koopa,
        "-riscv" | "-perf" => Mode::Riscv,
        _ => return Err(CompilerError::Usage),
    };
    let input = &args[2];
    let output = &args[4];

    let source =
        fs::read_to_string(input).map_err(|e| CompilerError::Io(format!("{input}: {e}")))?;

    // 1. Parse into an AST.
    let comp_unit = sysy::CompUnitParser::new()
        .parse(&source)
        .map_err(|e| CompilerError::Parse(e.to_string()))?;

    // 2. Lower to Koopa IR text.
    let koopa_text = ir::generate(&comp_unit).map_err(CompilerError::Ir)?;

    match mode {
        Mode::Koopa => {
            fs::write(output, koopa_text)
                .map_err(|e| CompilerError::Io(format!("{output}: {e}")))?;
        }
        Mode::Riscv => {
            // 3. Re-parse the IR with the koopa crate and emit RISC-V.
            let driver = Driver::from(koopa_text);
            let program = driver
                .generate_program()
                .map_err(|e| CompilerError::KoopaParse(format!("{e:?}")))?;
            let riscv = asm::generate(&program);
            fs::write(output, riscv).map_err(|e| CompilerError::Io(format!("{output}: {e}")))?;
        }
    }
    Ok(())
}
