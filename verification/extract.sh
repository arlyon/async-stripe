#!/usr/bin/env bash
# bash verification/extract.sh [SDK_ROOT] [Protocol|Pages|Refinement|Pre943|Overflow]
# No arguments for the full protocol. verify.sh supplies archived SDK roots
# for the two historical regression controls.
# Translate the actual crate; no copied or simplified version of RequestStrategy::test.
# Aeneas 2e3d4488280bb8a95411db81019a7854a784861f, Charon 9e193f0317dacc822cc864c1798b117c70dcf7df.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
sdk=$(realpath "${1:-$root}")
tools=$(realpath "${AENEAS_TOOLS:-$root/../aeneas-tools}")
proof=${2:-Protocol}
entry=crate::request_strategy::RequestStrategy::test
pages=crate::pagination::advance,crate::pagination::list_edge,crate::pagination::continuation,crate::prepare::resolve,crate::request_strategy::RequestStrategy::identity
modules=$proof
page_checks='Pages.buffered Pages.exhausted Pages.cursor Pages.direction Pages.ordered Pages.traversal Pages.preparation Pages.identity'
strategy_checks='delaySpec Refinement.backoffCorrect Refinement.immediateCorrect'
case $proof in
    Protocol)
        modules='Refinement Protocol Pages Response Authorization'
        entry=crate::retry::Ready::start,crate::retry::Ready::dispatch,crate::retry::InFlight::finish,crate::retry::Waiting::advance,crate::response::classify,crate::response::interrupted,$pages
        expected="$strategy_checks $page_checks"
        expected+=' Protocol.backoffTicks Protocol.sumCorrect Protocol.overflow'
        expected+=' Protocol.successRange Protocol.initial Protocol.transition Protocol.traceInvariant Protocol.decreases Protocol.resumeCorrect Protocol.dispatchSafe Protocol.noEarlySend'
        expected+=' Response.classification Response.interruption Response.noReplay Response.window Response.immediate Response.scheduled Response.lateWake Response.terminal Response.restricted Response.pageReplay'
        expected+=' Authorization.start Authorization.finish Authorization.advance Authorization.expired Authorization.dispatch'
        ;;
    Pages)
        entry=$pages
        expected=$page_checks
        ;;
    Refinement) expected=$strategy_checks ;;
    Pre943) expected=pre943Delayed ;;
    Overflow) expected=overflowBoundary ;;
    *) echo 'Expected Protocol, Pages, Refinement, Pre943 or Overflow' >&2; exit 2 ;;
esac
expected+=" fromSeconds fromWhole toNanos normalized addExact roundtrip"
installs="$tools/mise/installs"
charon=${CHARON:-$installs/github-aeneas-verif-charon/9e193f03/bin/charon}
aeneas=${AENEAS_ROOT:-$installs/github-aeneas-verif-aeneas/2e3d4488}
export CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$tools/target" CARGO_PROFILE_DEV_DEBUG=0
export PATH="${LEAN_BIN:-$HOME/.local/share/mise/installs/lean/4.36.0/bin}:$PATH"
mkdir -p "$root/target"
out=$(mktemp -d "$root/target/extract.XXXXXXXX")
echo "Extraction: $out"
cd "$sdk/async-stripe-client-core"
"$charon" cargo --preset=aeneas --sysroot default \
    --start-from="$entry" \
    --dest-file "$out/stripe_client_core.llbc" -- --locked --lib
cd "$out"
bash "$root/verification/time/extract.sh" "$charon" "$aeneas/bin/aeneas"
mkdir StripeClientCore
"$aeneas/bin/aeneas" -backend lean -split-files -dest StripeClientCore stripe_client_core.llbc
python3 "$root/verification/inventory.py" "$proof"
# Never compile the generated *_Template files: they declare external axioms.
cp "$root"/verification/{TypesExternal,FunsExternal}.lean StripeClientCore/
cp "$root/verification/Retry.lean" .
backend_path=$(cd "$aeneas/backends/lean" && lake env printenv LEAN_PATH)
export LEAN_PATH="$out:$backend_path"
for module in Retry Probe/{TypesExternal,Types,FunsExternal,Funs} StripeClientCore/{TypesExternal,Types,FunsExternal,Funs}; do
    lean -o "$module.olean" "$module.lean"
done
# Compile first. Only the independent audit module can supply evidence to the gate.
if [[ $proof == Protocol || $proof == Refinement ]]; then modules="Backoff $modules"; fi
modules="Duration $modules"
for m in $modules; do
    cp "$root/verification/$m.lean" .
    lean -DwarningAsError=true -o "$m.olean" "$m.lean"
done
{
    printf 'import %s\n' $modules
    printf '#print axioms %s\n' $expected
} > Audit.lean
lean -DwarningAsError=true Audit.lean | tee proof.log
# Fail closed if a proof depends on anything beyond Lean's standard foundations.
for theorem in $expected; do
    grep -Fxq -e "'$theorem' depends on axioms: [propext, Classical.choice, Quot.sound]" \
        -e "'$theorem' depends on axioms: [propext, Quot.sound]" proof.log
done
