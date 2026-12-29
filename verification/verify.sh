#!/usr/bin/env bash
# No downloads here. See README.md for prerequisites and the separate CI bootstrap.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-3}
export LEAN_BIN=${LEAN_BIN:-$HOME/.local/share/mise/installs/lean/4.36.0/bin}
export PATH="$LEAN_BIN:$PATH"
# Optional local mise link prefix, for tools built separately without global activation.
if [[ -n ${VERIFY_MISE_DATA:-} ]]; then
    export PATH="$VERIFY_MISE_DATA/installs/cargo-cargo-mutants/27.1.0/bin:$VERIFY_MISE_DATA/installs/cargo-cargo-fuzz/0.13.2/bin:$PATH"
fi
lean --version | grep -F 'version 4.36.0'
cargo mutants --version | grep -Fx 'cargo-mutants 27.1.0'
cargo fuzz --version | grep -Fx 'cargo-fuzz 0.13.2'
mkdir -p target
scratch=$(mktemp -d "$PWD/target/verify.XXXXXXXX")
export RETRY_ORACLE="$scratch/http-oracle"
lean --run verification/Retry.lean http > "$RETRY_ORACLE"
test "$(wc -l < "$RETRY_ORACLE")" -eq 64
cargo test --locked -p async-stripe-client-core
cargo test --locked -p async-stripe-client-core --features uuid
cargo test --locked -p async-stripe --lib
cargo test --locked -p async-stripe --lib --features uuid
cargo test --locked -p async-stripe-tests --test loopback --test pages --test pagination_session --test sans_io
bash verification/retry.sh . checked
bash verification/extract.sh
# Immutable regression controls, independent of local worktrees. No checkout or mutation.
for control in Pre943 Overflow; do
    case $control in
        Pre943) rev=b85b2c4d693841b44d01e1a0df257bcae78f1f22 ;;
        Overflow) rev=685fdf7117e8d9d5844f72d34c59f7a7aff96dfa ;;
    esac
    mkdir "$scratch/$control"
    git archive "$rev" | tar -x -C "$scratch/$control"
    bash verification/extract.sh "$scratch/$control" "$control"
done
bash verification/mutations.sh
cargo +nightly-2026-09-17 fuzz run exchange --dev --sanitizer none -- -runs=50000 -max_len=1024 -seed=943
