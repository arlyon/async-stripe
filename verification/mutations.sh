#!/usr/bin/env bash
# Select reviewable mutants with behavioral oracles, not arbitrary compile failures.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target
out=$(mktemp -d "$PWD/target/mutations.XXXXXXXX")
export TMPDIR="$out" CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
pattern='replace < with <= in (within_window|Delay|is_success|RequestStrategy)|replace && with [|][|] in Next|replace [+-] with [+-] in (Attempt|RequestStrategy|backoff_seconds)|replace (<< with >>|> with >=) in backoff_seconds|delete ! in (Ready|eligible|RequestStrategy::test|continuation|ListPaginator<T>::advance)|replace [|][|] with && in (continuation|interrupted)|replace match guard more|replace list_edge -> Option<T> with None|replace (eligible|within_window|retryable_status|is_success) -> bool with'
echo "Results: $out"
args=(-p async-stripe-client-core -f 'async-stripe-client-core/src/{pagination,retry,request_strategy,response}.rs' -F "$pattern")
cargo mutants --list "${args[@]}" > "$out/selected.txt"
test "$(wc -l < "$out/selected.txt")" -ge 29
cargo mutants "${args[@]}" --no-shuffle -j 1 -t 30 -o "$out" -- --locked
test "$(wc -l < "$out/mutants.out/caught.txt")" = "$(wc -l < "$out/selected.txt")"
