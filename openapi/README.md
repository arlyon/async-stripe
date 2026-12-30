# OpenAPI code generation

This crate generates async-stripe from Stripe's [OpenAPI specification](https://github.com/stripe/openapi). Run commands
from this directory. Use Rust 1.89 or newer; generated Rust is formatted with nightly rustfmt.

## Common commands

Generate, format, and install the result into the repository:

```console
cargo run --release -- generate
```

Generate without installing:

```console
cargo run --release -- generate --no-install
```

Generated files are staged in `out` by default. Use `generate --out <DIR>` to choose another directory. Custom
directories must be empty or belong to an earlier generator run; stale generated files are cleared before regeneration.
Formatting must succeed before installation.

Advance to the latest Stripe OpenAPI release and regenerate:

```console
cargo run --release -- generate --update-spec latest
```

An exact release such as `v2343` can be selected instead of `latest`.

Write the existing component and crate graphs:

```console
cargo run --release -- graph
```

`graph` writes `out/graphs/components_graph.txt` and `out/graphs/crate_graph.txt`.
`generate --emit-warnings` writes `<out>/crate_warnings.md` when inference warnings exist.

Commands use the OpenAPI release pinned in `version.json`. The managed `spec3.sdk.json` cache is downloaded
automatically when it is missing, malformed, or tagged with another release. Generation also synchronizes
`fixtures.json`. `generate --update-spec latest` or `generate --update-spec v2343` advances the pin after both inputs
are available. Use `cargo run -- --help` or a subcommand's `--help` for the complete interface.

CI verifies output compatibility by running `generate` and requiring the entire Git worktree to remain clean. This
exercises the same input synchronization, formatting, and installation path used to update generated code.

To confirm locally that a generator change leaves the output unchanged, run the same check. The checked-in `generated`
tree is the baseline, so start with it clean:

```sh
cargo run --release -- generate
git -C .. status --porcelain --untracked-files=all -- ':(exclude)openapi'
```

No output means nothing changed. Otherwise `git diff` shows exactly what the change did to the generated code.

## Pipeline

The generator has two descriptions of the code, and one step between them:

- `Api` (`src/api.rs`) is what Stripe declares, without saying how it looks in Rust.
- `RustApi` (`src/rust_api.rs`) is the Rust that will be generated: every struct, enum, field and type.

In both, every declaration is an item with an `ItemId`, and types refer to each other only by ID. An item keeps its ID
when it is lowered. The `Api` never changes once it is read. Lower builds the `RustApi`, Merge and Box change it, and the
stages after them only read it:

| Stage | Code | Decides |
|---|---|---|
| Read | `read/` | What the spec declares, including details it leaves to be guessed, like currencies and ID types. Components that no request or event leads to are then dropped. |
| Lower | `lower/` | The Rust declaration of every item that is used, including how the options of an enum are told apart. Applies overrides. |
| Merge | `merge.rs` | Which declarations within a component are the same and become one. |
| Box | `boxing.rs` | Which fields hold a `Box`, so that no type contains itself. |
| Analyze | `analyze.rs` | Which items are sent or received, and which can be `Copy` or `Eq`. |
| Name | `names.rs` | What everything is called. Items are named after where they were found in the spec unless Merge or an override chose something better. |
| Place | `place/` | The crate of every component, the file and visibility of every item, and the resulting crate dependencies. |
| Print | `print/` | Only how things are written, including how modules declare and export each other. |

`Bindings::build` in `src/bindings.rs` runs everything before Place and `CodeGen::new` runs the rest. The CLI then
writes the files to the staging directory, formats them, and installs them unless `--no-install` was given.

### Where changes belong

- **How something looks in Rust**, like an expandable that only holds an ID: `lower/`. Boxing, traits, crate
  dependencies and printing all follow from the `RustType` chosen there. ID types are currently written beside their
  models, so a reference to an ID still leads to the crate of the model. For ID-only expandables to need fewer shared
  types, `place_items` also has to put ID types in the shared crate, and `component_references` has to stop counting
  them.
- **Merging more types**: `merge.rs`. `Shape` is what has to match and `merged_name` decides whether matching
  items mean the same thing.
- **Different crates or files**: the Place stage. Names are chosen first, so moving a type does not rename it.

### Legacy behavior

Three pieces are not part of the design and exist only so that the output does not change. Searching `src` for `legacy`
finds them. The first two can be deleted without affecting anything else, and the third can be replaced on its own.
Removing any of them changes the public API:

- `LegacyLabels` in `merge.rs` stops identical types from being merged when the names or docs of their nested
  types differ. Without it, about 20% of all types are merged with another.
- `type_traits` in `analyze.rs` treats a `HashMap` as never being `Eq`, so types containing one do not derive it.
- `place/crate_inference.rs` chooses the same crates for requests as before, partly by comparing the names of
  components. Placing types by what uses them would not need it, but moves types between crates.

### Placement

Items are written beside whatever uses them, and ID types beside their models. Items merged within a component are
written with its types if its model uses them, and otherwise stay private to its requests. Only overrides get a module
of their own, in the shared crate. When a component's types are written to the shared crate, the crate with its requests
reexports them.

Generation fails if a file refers to an item that is private to another file, if names clash, if crates depend on each
other in a cycle, or if a response contains a union whose options cannot be told apart. Webhook feature gates follow from
where payloads are written, but the manifest of the webhook crate is handwritten and needs the matching dependency and
feature.

### Tests

`src/test_spec.rs` builds small specs, so tests start from what Stripe writes and check what a stage decided. The
unchanged-output check above covers the generated code itself.

## Generated artifacts

The staging workspace contains:

- `crates/async-stripe-*/`: generated domain and shared crates.
- `async-stripe-webhook/mod.rs`: webhook event deserialization.
- `tests/mod.rs`: generated API-shape tests.
- `crate_info.md`: the component-to-crate table.

The facade re-exports model types from their generated placement, so consumers generally do not need to know whether a
type is physically emitted in a domain crate or `async-stripe-shared`.

## Crate organization

Stripe model types contain many cross-resource references. Direct containment and polymorphic unions can form cycles, so
the current layout promotes types as needed into `async-stripe-shared`; request definitions remain in domain crates and
can be feature-gated per resource.

Expandable references that only hold an ID could remove many of those edges; see "Where changes belong".

`gen_crates.toml` declares generated crates and the explicit package or component assignments that seed inference. It is
resolved once against the full component catalog. Duplicate crate names, package owners, component owners, missing
`shared`, and unknown component names are errors; unknown names include nearby candidates. This file should state only
intentional seed assignments—the remaining placement is derived from the reference graph.

Rare exceptions live in `src/lower/overrides.rs`. Each override selects one request parameter and gives its type a public
name and module in the shared crate. Generation fails if the parameter no longer exists.
