# Stripe v1 protocol verification

Run `mise run verify` from the workspace root, or `bash verification/verify.sh` in an already configured shell. The verification step uses locked dependencies, loopback servers and synthetic data. It needs the two historical Git commits named in `verify.sh`, not a shallow checkout. The outputs are under `target/`; generated Lean and mutation workspaces are not source files.

## Tools

Use Rust 1.89 for the SDK, the installed 2026-09-17 nightly with `rust-src` and `rustc-dev` for Charon and cargo-fuzz, Python 3 for the dependency inventory, Lean 4.36.0, jq, cargo-mutants 27.1.0 and cargo-fuzz 0.13.2. `verification/bootstrap.sh` is a separate **networked installation** for a fresh Linux CI runner with Rustup, Lean, OPAM 2.6.1, a C/C++ toolchain, pkg-config and GMP headers. It builds the pinned Aeneas and Charon archives, using OCaml 5.3.0 and the upstream Lake manifest. OPAM transitive versions are resolved at install time. See `.github/workflows/protocol.yml` for the commands and environment. Do not run the bootstrap for every check.

For an existing build set `AENEAS_ROOT` to the directory containing `bin/aeneas` and `backends/lean`, `CHARON` to the Charon executable, `LEAN_BIN` to the Lean bin directory and `AENEAS_TOOLS` to a writable tool workspace. The default local layout uses a sibling `aeneas-tools` with versioned Mise links. If using a separate Mise data directory for the Cargo tools, set `VERIFY_MISE_DATA` to that directory. Otherwise put both Cargo plugins on PATH. Pre-fetch the main and fuzz locks before going offline.

## What is automated

- `bash verification/extract.sh` runs Charon against the real Rust crate, generates Lean with Aeneas and checks the handwritten theorems. The runner generates `Audit.lean` from its required theorem list and imports the compiled proofs. Only that separate module produces `proof.log`. The gate requires each named result, treats warnings as errors on proof files and accepts only the listed Lean foundations. External templates containing axioms are never imported. `Pre943` and `Overflow` prove concrete counterexamples against archived revisions, not merely expected compiler failures.
- `bash verification/retry.sh . checked` compares Rust decisions with the executable specification, then exercises all status/header combinations at selected boundaries, finite scripts and a deterministic random sweep. The HTTP suite compares request counts and elapsed virtual time for 64 scripts.
- `bash verification/mutations.sh` runs a selected set of cargo-mutants operators on disposable copies. A surviving, timed out or unbuildable selected mutant is a failure. See the run's `selected.txt` and `mutants.out/`. This is not a whole-repository mutation score.
- `cargo +nightly-2026-09-17 fuzz run exchange --dev --sanitizer none -- -runs=50000 -max_len=1024 -seed=943` exercises header/body parsing and retry scheduling with libFuzzer coverage feedback. This bounded check does not run a memory sanitizer. Preserve reproducers as deterministic tests before fixing a failure.

## Arithmetic and dependency boundary

`time/extract.sh` builds metadata-only `core` and `compiler_builtins` from the pinned nightly sources in the extraction directory. `-Zalways-encode-mir -Zmir-opt-level=0` preserves inspectable dependency bodies. This does not patch the installed sysroot or change SDK compiler flags. `time/probe.rs` supplies entry points, not a replacement implementation. `TypesExternal.lean` and `FunsExternal.lean` link the SDK extraction to these extracted definitions.

`Duration.lean` checks whole seconds, nanosecond conversion, normalized construction and checked addition (including carry and overflow) against natural-number nanoseconds. Only the bounded `Nanoseconds` representation, zero, projection and unchecked construction are modeled locally for this extraction. `Backoff.lean` compares the Rust shift with mathematical exponentiation. Retry indices 1–64 have delays 1 through 2^63 seconds; 64 is not a cap in seconds. The initial send is immediate. Only archived controls use the checked-overflow `pow` model.

`inventory.py` compares each extraction's external templates against an exact name inventory and rejects partial output. Review the source, generated bodies and models before accepting any changes. The inventory cannot detect changes in built-in model semantics, establish model fidelity, or prove equivalence between the verification build and optimized machine code.

## Proof automation

`resultEqOk` in `Refinement.lean` lets Aeneas prove an exact result by showing total correctness with an equality postcondition. After `apply resultEqOk`, unfold the extracted function and try `step*` (`step*?` for a suggested script). Aeneas uses registered contracts for checked arithmetic and `Protocol.ticksSpec` for valid clock reads. Keep explicit proof steps where they make the invariant clearer or avoid expensive search.

## Retry capabilities

`Ready::start` binds the request method once. `Ready::dispatch` consumes a permit and releases a request clone plus an `InFlight` token. `InFlight::finish` and `Waiting::advance` apply the window internally. Compile-fail doctests cover invalid transitions and token reuse. Dropping a token abandons the operation, not a guarantee that a dispatched request was cancelled on the network.

`Authorization.lean` checks the extracted public transitions against the policy. Dispatch assumes a faithful native clone for request identity; expiry rejection does not depend on clone behavior. The caller must supply the true method and fresh monotonic offsets and send the released request only once. The check is at release, not at network delivery.

## Response headers, pagination and request materialization

- `Headers.lean` proves the extracted comparison loop terminates and agrees with ASCII folding of names and exact byte equality of values. The actual `u8::to_ascii_lowercase` body is extracted. A fold of the extracted `ResponseHead::observe` over any finite list of byte pairs is independent of field order: any exact `false` wins, then any exact `true`, otherwise no hint. Supplying every field and turning HTTP names into byte slices are adapter/iterator assumptions. `Replay.lean` composes this fold with both extracted response paths and `InFlight::finish`, including a terminal result for every veto.
- `Session.lean` proves, by induction on successful continuations, that `Session::current` retains the original path, overrides and cursor direction, and every non-cursor lookup is unchanged. `Session::follow` changes just the cursor or ends the session; exhaustion is sticky. The dictionary contract is single-field insertion on a JSON object (or initially null parameters); actual serde_json storage, empty-token filtering, seen-set membership and async/blocking orchestration are tested. The theorem applies between explicit configuration changes, not to a bare response that lost its request.
- `Materialize.lean` checks the extracted override, key selection, URL assembly, seven header slots, body, method and execution parts. The generator is a single-use input, not a proof of UUID uniqueness. `Replay.identity` covers arbitrary retry prefixes at the prepared-request level. The native adapters must faithfully convert and clone the plan. Tests cover that boundary, configuration construction, header validation, iterator filtering and serialization. No query or body codec is reimplemented in Lean.

The URL proof assumes representable UTF-8 strings. `FunsExternal.lean` models string cloning, borrowing, appending and the isolated `relative_path` primitive (`trim_start_matches('/')`, whose `Pattern` implementation is not translatable). `Materialize.viewExact` proves byte-view round trips for strings fitting `usize`. These models are not used to compare retry headers. Changes to the named primitives require review even if the inventory is unchanged.

## Interrupted HTTP responses

`Transport::send` returns the final response head and an unread body. `read_body` shares the same per-attempt timer. Before headers arrive, failures retain the transport retry policy. Once the runtime observes a head, an explicit veto or 2xx status makes a body error or timeout terminal, preserving the original error. Otherwise an incomplete body retains transport retry behavior, including for non-2xx statuses without guidance.

`Response.interruption` proves the classification for arbitrary statuses and parsed hints. `Response.noReplay` composes it with the extracted `InFlight::finish` transition. Native HTTP framing, the point at which native clients make headers available, and cancellation of runtime timers are integration-test boundaries, not covered by those proofs.

## Assumptions and limits

The specification and proofs are maintained by hand. Lean checks the extracted functions against them; it cannot decide whether a policy matches Stripe. The trusted boundary includes Rust/Charon/Aeneas translation, Aeneas built-ins, the primitive models in `time/` and the string operations above, monotonic clock readings from one origin, runtime polling, native request cloning, JSON and URL codecs, and actual network delivery. The pagination proof models FIFO storage and finite page sequences. Set membership, data decoding and transport equivalence are covered by tests, not a proof of the asynchronous drivers. An endless server issuing fresh tokens need not terminate.

Policy audit against Stripe v1:

- [Low-level errors](https://docs.stripe.com/error-low-level#should-retry) and [Stripe Node](https://github.com/stripe/stripe-node/blob/master/src/RequestSender.ts), [Python](https://github.com/stripe/stripe-python/blob/master/stripe/_http_client.py) and [Go](https://github.com/stripe/stripe-go/blob/master/stripe.go): explicit retry guidance overrides fallback status policy, within budget. Success is terminal. A veto wins on conflicting headers; malformed hints are ignored. The existing fallback list (409, 424, 429, 500–504), exact delay schedule, and immediate `Retry` mode are local compatibility choices, not universal Stripe rules. Stripe recommends backoff for rate limits.
- [Idempotent requests](https://docs.stripe.com/api/idempotent_requests): keys matter for POSTs. The optional `uuid` feature provides automatic keys. Without it a POST retry may duplicate an operation. No key is forced. Existing GET/DELETE header behavior is preserved although Stripe says keys have no effect there. The client stops POST replay at 24 hours from this logical request's start; it cannot know the age of an externally reused key. This is not exactly-once delivery. A cached 500 can be replayed and its side effects are indeterminate.
- [Lists](https://docs.stripe.com/api/pagination) and [search](https://docs.stripe.com/api/pagination/search): forward uses the last ID, backward the first; search uses the opaque next-page token. Missing, empty or repeated cursors stop after buffered items. Items are preserved in response order, not deduplicated across changing server snapshots.
