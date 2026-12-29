#!/usr/bin/env bash
# Networked provisioning for a fresh Linux CI runner. Deliberately separate from verify.sh.
set -euo pipefail
: "${VERIFY_TOOLS:?set VERIFY_TOOLS to a new, absolute directory}"
[[ $VERIFY_TOOLS == /* ]]
mkdir "$VERIFY_TOOLS"
root=$PWD
nightly=nightly-2026-09-17
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2} CARGO_PROFILE_DEV_DEBUG=0
rustup toolchain install "$nightly" --profile minimal --component rustc-dev,llvm-tools,rust-src,miri
cargo +"$nightly" install --locked --version '=0.13.2' cargo-fuzz
cargo +"$nightly" install --locked --version '=27.1.0' cargo-mutants
cd "$VERIFY_TOOLS"
fetch() {
    local repo=$1 pin=$2 checksum=$3
    curl -fsSL "https://codeload.github.com/AeneasVerif/$repo/tar.gz/$pin" -o "$repo.tgz"
    echo "$checksum  $repo.tgz" | sha256sum --check
    mkdir "$repo"
    tar xzf "$repo.tgz" -C "$repo" --strip-components=1
}
export CHARON_GIT_COMMIT=9e193f0317dacc822cc864c1798b117c70dcf7df
fetch charon "$CHARON_GIT_COMMIT" f857625663eb498a10ea6fe356fa2435a4e105ea381844573fef5c62750dae27
fetch aeneas 2e3d4488280bb8a95411db81019a7854a784861f f680313171f34ebf3265a5c890dcecebc17a3d429c1de09e3e25c7fabafba6bc
grep -Fxq "$CHARON_GIT_COMMIT" aeneas/charon-pin
ln -s ../charon aeneas/charon
(cd charon/charon && cargo +"$nightly" build --locked --no-default-features --features rustc --bin charon --bin charon-driver)
mkdir -p charon/bin aeneas/bin
ln -s ../charon/target/debug/{charon,charon-driver} charon/bin/
export OPAMROOT="$VERIFY_TOOLS/opam-root"
opam init --bare --no-setup -y
opam switch create 5.3.0 ocaml-base-compiler.5.3.0 -y
opam install --switch=5.3.0 ./aeneas/src --deps-only -y
opam install --switch=5.3.0 ppx_deriving_hash.0.1.5 -y
(cd aeneas && opam exec --switch=5.3.0 -- dune build --root src main.exe)
ln -s ../src/_build/default/main.exe aeneas/bin/aeneas
(cd aeneas/backends/lean && lake exe cache get && lake build Aeneas)
cd "$root"
cargo fetch --locked
cargo +"$nightly" fetch --locked --manifest-path fuzz/Cargo.toml
