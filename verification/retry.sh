#!/usr/bin/env bash
# From the verification worktree: bash verification/retry.sh [SDK_ROOT] [checked]
# Use checked only for the stop-on-overflow patch. Requires Lean 4.36 and jq.
set -euo pipefail
sdk=$(realpath "${1:-.}")
mode=${2:-baseline}
case $mode in baseline|checked) ;; *) echo 'expected baseline or checked' >&2; exit 2;; esac
mkdir -p target
scratch=$(mktemp -d "$PWD/target/retry.XXXXXXXX")
"${LEAN:-lean}" --run verification/Retry.lean "$mode" > "$scratch/decisions"
cargo build --profile "${PROFILE:-dev}" --manifest-path "$sdk/Cargo.toml" --offline --locked -p async-stripe-client-core \
    --message-format=json-render-diagnostics > "$scratch/build.jsonl"
lib=$(jq -er 'select(.reason=="compiler-artifact" and .target.name=="stripe_client_core")
    | .filenames[] | select(endswith(".rlib"))' "$scratch/build.jsonl")
rustc --edition 2024 verification/compare.rs -L "dependency=$(dirname "$lib")/deps" \
    --extern "stripe_client_core=$lib" -o "$scratch/compare"
"$scratch/compare" "$mode" < "$scratch/decisions"
