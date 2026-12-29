# Stripe v1 protocol verification

Run `mise run verify` from the workspace root, or `bash verification/verify.sh` in an already configured shell. The verification step uses locked dependencies, loopback servers and synthetic data. It needs the two historical Git commits named in `verify.sh`, not a shallow checkout. The outputs are under `target/`; generated Lean and mutation workspaces are not source files.

## Tools

Use Rust 1.89 for the SDK, the 2026-09-17 nightly for Charon and cargo-fuzz, Lean 4.36.0, jq, cargo-mutants 27.1.0 and cargo-fuzz 0.13.2. `verification/bootstrap.sh` is a separate **networked installation** for a fresh Linux CI runner with Rustup, Lean, OPAM 2.6.1, a C/C++ toolchain, pkg-config and GMP headers. It builds the pinned Aeneas and Charon archives, using OCaml 5.3.0 and the upstream Lake manifest. OPAM transitive versions are resolved at install time. See `.github/workflows/protocol.yml` for the commands and environment. Do not run the bootstrap for every check.

For an existing build set `AENEAS_ROOT` to the directory containing `bin/aeneas` and `backends/lean`, `CHARON` to the Charon executable, `LEAN_BIN` to the Lean bin directory and `AENEAS_TOOLS` to a writable tool workspace. The default local layout uses a sibling `aeneas-tools` with versioned Mise links. If using a separate Mise data directory for the Cargo tools, set `VERIFY_MISE_DATA` to that directory. Otherwise put both Cargo plugins on PATH. Pre-fetch the main and fuzz locks before going offline.

## What is automated

- `bash verification/extract.sh` runs Charon against the real Rust crate, generates Lean with Aeneas and checks the handwritten theorems. The runner generates `Audit.lean` from its required theorem list and imports the compiled proofs. Only that separate module produces `proof.log`. The gate requires each named result, treats warnings as errors on proof files and accepts only the listed Lean foundations. External templates containing axioms are never imported. `Pre943` and `Overflow` prove concrete counterexamples against archived revisions, not merely expected compiler failures.
- `bash verification/retry.sh . checked` compares Rust decisions with the executable specification, then exercises all status/header combinations at selected boundaries, finite scripts and a deterministic random sweep. The HTTP suite compares request counts and elapsed virtual time for 64 scripts.
- `bash verification/mutations.sh` runs a selected set of cargo-mutants operators on disposable copies. A surviving, timed out or unbuildable selected mutant is a failure. See the run's `selected.txt` and `mutants.out/`. This is not a whole-repository mutation score.
- `cargo +nightly-2026-09-17 fuzz run exchange --dev --sanitizer none -- -runs=50000 -max_len=1024 -seed=943` exercises header/body parsing and retry scheduling with libFuzzer coverage feedback. This bounded check does not run a memory sanitizer. Preserve reproducers as deterministic tests before fixing a failure.

## Proof automation

`resultEqOk` in `Refinement.lean` lets Aeneas prove an exact result by showing total correctness with an equality postcondition. After `apply resultEqOk`, unfold the extracted function and try `step*` (`step*?` for a suggested script). Aeneas uses registered contracts for checked arithmetic and `Protocol.ticksSpec` for valid clock reads. This proves the latter against the external duration model, not Rust's standard library. Keep explicit proof steps where they make the invariant clearer or avoid expensive search.

## Retry capabilities

`Ready::start` binds the request method once. `Ready::dispatch` consumes a permit and releases a request clone plus an `InFlight` token. `InFlight::finish` and `Waiting::advance` apply the window internally. Compile-fail doctests cover invalid transitions and token reuse. Dropping a token abandons the operation, not a guarantee that a dispatched request was cancelled on the network.

`Authorization.lean` checks the extracted public transitions against the policy. Dispatch assumes a faithful native clone for request identity; expiry rejection does not depend on clone behavior. The caller must supply the true method and fresh monotonic offsets and send the released request only once. The check is at release, not at network delivery.

## Interrupted HTTP responses

`Transport::send` returns the final response head and an unread body. `read_body` shares the same per-attempt timer. Before headers arrive, failures retain the transport retry policy. Once the runtime observes a head, an explicit veto or 2xx status makes a body error or timeout terminal, preserving the original error. Otherwise an incomplete body retains transport retry behavior, including for non-2xx statuses without guidance.

`Response.interruption` proves the classification for arbitrary statuses and parsed hints. `Response.noReplay` composes it with the extracted `InFlight::finish` transition. HTTP parsing, the point at which native clients make headers available, and cancellation of runtime timers are integration-test boundaries, not covered by those proofs.

## Assumptions and limits

The specification and proofs are maintained by hand. Lean checks the extracted functions against them; it cannot decide whether a policy matches Stripe. The trusted boundary includes Rust/Charon/Aeneas translation, standard-library contracts in `TypesExternal.lean` and `FunsExternal.lean`, monotonic clock readings from one origin, runtime polling, native request cloning, JSON and URL codecs, and actual network delivery. The pagination proof models FIFO storage and finite page sequences. Set membership, data decoding and transport equivalence are covered by tests, not a proof of the asynchronous drivers. An endless server issuing fresh tokens need not terminate.

Policy audit against Stripe v1:

- [Low-level errors](https://docs.stripe.com/error-low-level#should-retry) and [Stripe Node](https://github.com/stripe/stripe-node/blob/master/src/RequestSender.ts), [Python](https://github.com/stripe/stripe-python/blob/master/stripe/_http_client.py) and [Go](https://github.com/stripe/stripe-go/blob/master/stripe.go): explicit retry guidance overrides fallback status policy, within budget. Success is terminal. A veto wins on conflicting headers; malformed hints are ignored. The existing fallback list (409, 424, 429, 500–504), exact delay schedule, and immediate `Retry` mode are local compatibility choices, not universal Stripe rules. Stripe recommends backoff for rate limits.
- [Idempotent requests](https://docs.stripe.com/api/idempotent_requests): keys matter for POSTs. The optional `uuid` feature provides automatic keys. Without it a POST retry may duplicate an operation. No key is forced. Existing GET/DELETE header behavior is preserved although Stripe says keys have no effect there. The client stops POST replay at 24 hours from this logical request's start; it cannot know the age of an externally reused key. This is not exactly-once delivery. A cached 500 can be replayed and its side effects are indeterminate.
- [Lists](https://docs.stripe.com/api/pagination) and [search](https://docs.stripe.com/api/pagination/search): forward uses the last ID, backward the first; search uses the opaque next-page token. Missing, empty or repeated cursors stop after buffered items. Items are preserved in response order, not deduplicated across changing server snapshots.
