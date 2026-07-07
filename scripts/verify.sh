#!/bin/bash
#
# End-to-end verification for the SysY compiler on Linux (or WSL2 Ubuntu).
#
# For every SysY program in tests/sysy/ this script:
#   1. builds the compiler (cargo build --release),
#   2. emits Koopa IR (-koopa) and RISC-V assembly (-riscv),
#   3. assembles + links the RISC-V with the SysY runtime library,
#   4. runs the result under qemu-riscv32 and prints its output and exit code,
#   5. cross-checks the exit code / stdout against a native (x86) build of the
#      same source treated as C (SysY is a strict C subset here).
#
# Prerequisites (Debian/Ubuntu):
#   sudo apt-get install -y clang lld qemu-user-static gcc
#   # SysY runtime lib (GPLv3, fetched here, not vendored):
#   git clone https://github.com/pku-minic/sysy-runtime-lib.git
#   (build libsysy.a for rv32 — see README "Verification").
#
# Usage: scripts/verify.sh [path-to-libsysy-dir]
set -u

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
RT_DIR="${1:-$ROOT/sysy-runtime-lib/build}"
CFLAGS="-target riscv32-unknown-linux-elf -march=rv32im -mabi=ilp32"
WORK="$ROOT/results/work"
mkdir -p "$WORK"

echo ">> building compiler"
cargo build --release --manifest-path "$ROOT/Cargo.toml" || exit 1
CC="$ROOT/target/release/compiler"

# Minimal native SysY runtime shim + header for the reference build.
cat > "$WORK/sysy.h" <<'EOF'
int getint(); int getch(); int getarray(int a[]);
void putint(int); void putch(int); void putarray(int, int[]);
void starttime(); void stoptime();
EOF
cat > "$WORK/shim.c" <<'EOF'
#include <stdio.h>
int getint(){int x;if(scanf("%d",&x)!=1)return 0;return x;}
int getch(){return getchar();}
int getarray(int a[]){int n,i;if(scanf("%d",&n)!=1)return 0;for(i=0;i<n;i++)scanf("%d",&a[i]);return n;}
void putint(int x){printf("%d",x);}
void putch(int x){putchar(x);}
void putarray(int n,int a[]){int i;printf("%d:",n);for(i=0;i<n;i++)printf(" %d",a[i]);printf("\n");}
void starttime(){} void stoptime(){}
EOF

pass=0; total=0
for c in "$ROOT"/tests/sysy/*.c; do
  name="$(basename "$c" .c)"
  total=$((total+1))
  "$CC" -koopa "$c" -o "$WORK/$name.koopa" || { echo "FAIL(koopa) $name"; continue; }
  "$CC" -riscv "$c" -o "$WORK/$name.S"     || { echo "FAIL(riscv) $name"; continue; }
  clang -c "$WORK/$name.S" -o "$WORK/$name.o" $CFLAGS || { echo "FAIL(asm) $name"; continue; }
  ld.lld "$WORK/$name.o" -L "$RT_DIR" -lsysy -o "$WORK/$name.elf" || { echo "FAIL(link) $name"; continue; }
  got="$(qemu-riscv32-static "$WORK/$name.elf" </dev/null)"; gc=$?

  gcc -w -include "$WORK/sysy.h" "$c" "$WORK/shim.c" -o "$WORK/$name.ref" 2>/dev/null
  ref="$("$WORK/$name.ref" </dev/null)"; rc=$?

  if [ "$got" = "$ref" ] && [ "$((gc & 255))" = "$((rc & 255))" ]; then
    echo "PASS $name  (exit=$gc, stdout=[$got])"
    pass=$((pass+1))
  else
    echo "FAIL $name  got(exit=$gc,[$got]) ref(exit=$rc,[$ref])"
  fi
done
echo "== $pass/$total passed =="
