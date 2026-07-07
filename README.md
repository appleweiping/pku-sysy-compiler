# pku-sysy-compiler

> A from-scratch **SysY → Koopa IR → RISC-V** compiler in Rust — an independent
> implementation of the **PKU Compiler Practice** (北京大学编译实践) course, part of a
> [csdiy.wiki](https://csdiy.wiki/) full-catalog build.

![status](https://img.shields.io/badge/status-complete-brightgreen)
![tests](https://img.shields.io/badge/official%20tests-110%2F110-brightgreen)
![language](https://img.shields.io/badge/Rust-informational)
![license](https://img.shields.io/badge/license-MIT-blue)

## Overview

SysY is a subset of C used in the Chinese undergraduate compiler course and the
national compiler design contest. This project is a complete SysY compiler that
lowers a `.c` source file to **Koopa IR** (the course's education-oriented SSA-
capable IR) and then to **RISC-V (RV32IM) assembly**, exactly matching the
command-line interface the course's online judge expects.

The full pipeline is implemented — nothing is stubbed:

```
SysY source ──▶ lexer/parser (LALRPOP) ──▶ AST
            ──▶ AST → Koopa IR (text, our own lowering)
            ──▶ Koopa IR → RISC-V (walk the parsed IR, emit RV32IM)
```

The compiler covers the entire mandatory language: constants and variables,
the full expression grammar with correct precedence, block scoping, `if/else`
with short-circuit `&&`/`||`, `while`/`break`/`continue`, functions (including
recursion) and the SysY runtime library, global variables/constants, and
multi-dimensional arrays with C-style nested initializers and array parameters.

## Results (measured on WSL2 Ubuntu 24.04, x86-64, CPU only)

Verified against the **official** PKU test suite
([pku-minic/compiler-dev-test-cases](https://github.com/pku-minic/compiler-dev-test-cases)):
each case is compiled to RISC-V, assembled with `clang`, linked against the SysY
runtime with `ld.lld`, run under `qemu-riscv32-static`, and its stdout + exit
code compared against a native reference build.

| Level | Feature | Result (SysY → RISC-V) |
|---|---|---|
| Lv1 | `main`, `return`, int literals (dec/oct/hex) | **7/7** |
| Lv3 | unary / arithmetic / relational / logical exprs | **28/28** |
| Lv4 | constants and variables | **14/14** |
| Lv5 | blocks and scope (shadowing) | **7/7** |
| Lv6 | `if` / `else`, short-circuit evaluation | **8/8** |
| Lv7 | `while`, `break`, `continue` | **12/12** |
| Lv8 | functions, recursion, globals, I/O library | **12/12** |
| Lv9 | arrays: 1-D / N-D, params, globals, initializers | **22/22** |
| **Total** | | **110/110** |

All 110 cases also emit valid Koopa IR that round-trips through the `koopa`
crate's parser. See [`results/`](results/) for the full summary, sample IR/ASM,
and real run transcripts. For example, the `fib(10)` demo (recursion + iteration
+ globals + I/O):

```
$ qemu-riscv32-static 03_functions.elf
55 55
$ echo $?  ->  55
```

## Implemented assignments

- [x] **Lv1 — `main` function**: front-end skeleton, minimal Koopa IR / RISC-V.
- [x] **Lv2 — target code generation**: Koopa IR → RISC-V backend.
- [x] **Lv3 — expressions**: unary, `* / %`, `+ -`, comparisons, `&& || !`.
- [x] **Lv4 — constants & variables**: compile-time const folding, `alloc`/`load`/`store`.
- [x] **Lv5 — blocks & scope**: scoped symbol table with shadowing and renaming.
- [x] **Lv6 — `if` statements**: control-flow lowering + short-circuit logic.
- [x] **Lv7 — `while` statements**: loops with `break` / `continue` targets.
- [x] **Lv8 — functions & globals**: definitions, calls, recursion, SysY runtime, globals.
- [x] **Lv9 — arrays**: 1-D / multi-dimensional arrays, nested/partial initializers,
      array parameters (pointer decay via `getptr`/`getelemptr`), global arrays.

## Project structure

```
pku-sysy-compiler/
├── src/
│   ├── main.rs          # CLI: `compiler -koopa|-riscv|-perf in.c -o out`
│   ├── ast.rs           # SysY abstract syntax tree
│   ├── sysy.lalrpop     # LALRPOP grammar (LR(1), dangling-else resolved)
│   ├── ir/              # AST → Koopa IR (text)
│   │   ├── scope.rs     #   scoped symbol table + Koopa type model
│   │   ├── eval.rs      #   compile-time constant folding
│   │   ├── array.rs     #   array types + nested initializer flattening
│   │   └── gen.rs       #   statement/expression lowering, control flow
│   └── asm/             # Koopa IR → RISC-V (RV32IM)
│       ├── frame.rs     #   per-function stack frame planning
│       └── func.rs      #   instruction selection + calling convention
├── build.rs             # runs LALRPOP at build time
├── tests/sysy/          # our own end-to-end SysY test programs
├── scripts/verify.sh    # reproducible end-to-end verification
└── results/             # measured outputs, sample IR/ASM, transcripts
```

## How to run

The compiler builds with a single `cargo build` and needs no external tools to
*compile* SysY. Verifying the generated RISC-V additionally uses `clang`,
`ld.lld` and `qemu-riscv32`.

```bash
# Build the compiler (cargo build --release also satisfies the OJ requirement).
cargo build --release

# Emit Koopa IR:
./target/release/compiler -koopa input.c -o output.koopa

# Emit RISC-V assembly:
./target/release/compiler -riscv input.c -o output.S
```

### Reproducing the verified results

On Debian/Ubuntu (or WSL2 Ubuntu):

```bash
sudo apt-get install -y clang lld qemu-user-static gcc

# Build the SysY runtime library for rv32 (GPLv3 — fetched, not vendored):
git clone https://github.com/pku-minic/sysy-runtime-lib.git
cd sysy-runtime-lib
make libsysy NO_LIBC=1 \
  ADD_CFLAGS="-target riscv32-unknown-linux-elf -march=rv32im -mabi=ilp32"
ar rcs build/libsysy.a build/obj/sysy.o build/obj/nolibc/*.o   # if llvm-ar is absent
cd ..

# Run the end-to-end verification over tests/sysy/:
scripts/verify.sh ./sysy-runtime-lib/build
```

To run the full official suite, clone
[`pku-minic/compiler-dev-test-cases`](https://github.com/pku-minic/compiler-dev-test-cases)
and point the same assemble/link/run steps at each `.c`.

## Verification

Because the official `maxxing/compiler-dev` Docker autotest image was not usable
on the build host, an equivalent native harness was built that performs the same
steps autotest does:

1. compile each SysY case with our compiler (`-riscv`),
2. `clang -c --target=riscv32 -march=rv32im -mabi=ilp32`,
3. `ld.lld … -lsysy` against the SysY runtime,
4. run under `qemu-riscv32-static`, capture stdout + exit code,
5. compare against a native (x86) build of the same source (SysY ⊂ C).

This yielded **110/110** on the official cases (see the table above and
[`results/test-summary.txt`](results/test-summary.txt)). The `-koopa` output was
independently validated by re-parsing every emitted IR with the `koopa` crate
(the same parser the RISC-V backend uses).

## Tech stack

- **Rust** (edition 2021).
- [**LALRPOP**](https://github.com/lalrpop/lalrpop) 0.20 — LR(1) parser generator.
- [**koopa**](https://crates.io/crates/koopa) 0.0.7 — Koopa IR parsing / in-memory
  representation, used by the RISC-V backend.
- Verification: `clang` + `ld.lld` + `qemu-riscv32-static` + the SysY runtime.

## Key ideas / what I learned

- **A two-stage IR pipeline**: emitting Koopa IR as *text* keeps the lowering
  logic explicit and auditable, and re-parsing it with the `koopa` crate gives a
  free full type/consistency check before RISC-V generation.
- **Short-circuit evaluation** of `&&`/`||` implemented with a result slot and
  conditional branches, matching C semantics rather than eager `and`/`or`.
- **Scoped symbol tables with renaming** so shadowed locals and `const`s get
  distinct Koopa symbols while respecting SysY block-scope rules.
- **Arrays as memory**: nested/partial initializers are flattened per the spec's
  brace-alignment rules; array *parameters* decay to pointers and are indexed
  with `getptr` for the first (contracted) dimension and `getelemptr` after.
- **A correct-first RISC-V backend**: a simple every-value-on-the-stack model
  plus careful large-immediate / stack-offset handling and the RV32 calling
  convention — correctness the functional judge rewards, without premature
  register allocation.

## Credits & license

Based on the **PKU Compiler Practice** course
([online documentation](https://pku-minic.github.io/online-doc/),
[csdiy entry](https://csdiy.wiki/编译原理/PKU-Compilers/)) by Peking University and
the [pku-minic](https://github.com/pku-minic) project (Koopa IR, SysY spec,
runtime library, test cases). This repository is an independent educational
reimplementation; all course materials, the SysY specification, the Koopa IR
design, and the test cases belong to their original authors. The SysY runtime
library is GPLv3 and is **not** vendored here — it is fetched at verification
time. Original code in this repository is released under the
[MIT License](LICENSE).
