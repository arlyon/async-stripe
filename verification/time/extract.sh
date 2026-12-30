#!/usr/bin/env bash
# Called in the fresh output directory by extract.sh. Never modify the installed sysroot.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
charon=$1
aeneas=$2
nightly=nightly-2026-09-17
compiler=$(rustup which --toolchain "$nightly" rustc)
sysroot=$("$compiler" --print sysroot)
src=$sysroot/lib/rustlib/src/rust/library
host=$("$compiler" -vV | awk '/^host:/ {print $2}')
test -n "$host" && test -f "$src/core/src/lib.rs" || { echo "Missing $nightly rust-src" >&2; exit 1; }
libs=$PWD/mini/lib/rustlib/$host/lib
mkdir -p "$libs" Probe
flags=(--edition=2024 --crate-type=rlib --emit=metadata -Zalways-encode-mir -Zmir-opt-level=0)
"$compiler" "${flags[@]}" --crate-name core -Cdebug-assertions=no -Coverflow-checks=yes \
    -o "$libs/libcore.rmeta" "$src/core/src/lib.rs"
"$compiler" "${flags[@]}" --sysroot "$PWD/mini" --crate-name compiler_builtins \
    --cfg 'feature="compiler-builtins"' -o "$libs/libcompiler_builtins.rmeta" \
    "$src/compiler-builtins/compiler-builtins/src/lib.rs"
CHARON_TOOLCHAIN_IS_IN_PATH=1 PATH="$sysroot/bin:$PATH" LD_LIBRARY_PATH="$sysroot/lib:${LD_LIBRARY_PATH:-}" \
    "$charon" rustc --preset=aeneas --sysroot "$PWD/mini" --dest-file probe.llbc \
    --start-from=crate::make,crate::ticks,crate::add --include core::time \
    -- --edition=2024 --crate-type=lib --crate-name probe "$here/probe.rs"
"$aeneas" -backend lean -split-files -dest Probe probe.llbc
cp "$here"/{TypesExternal,FunsExternal}.lean Probe/
