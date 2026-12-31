# OpenAPI code generation

This crate generates async-stripe from Stripe's [OpenAPI specification](https://github.com/stripe/openapi). Run
commands from this directory. Generated code is formatted with nightly rustfmt, which has to be installed.

## Commands

```sh
# Generate and format code in `out`, then copy it into the repository
cargo run --release -- generate
# Only write the result to `out`
cargo run --release -- generate --no-install
# Move to the latest Stripe release, or to an exact one such as `v2343`
cargo run --release -- generate --update-spec latest
# Write the component and crate graphs to `out/graphs`
cargo run --release -- graph
```

`--help` lists the other commands and options. The Stripe release in use is pinned in `version.json`, and its spec is
downloaded to `spec3.sdk.json` when that is missing, malformed or from another release.

### Checking a change

CI fails if generating leaves any change in the repository. To see what a change to the generator does to the
generated code, start from a clean `generated` tree and run:

```sh
cargo run --release -- generate
git -C .. status --short -- ':(exclude)openapi'
```

No output means that nothing changed. Tests of single stages build small specs with `src/test_spec.rs`.

## Pipeline

The generator has two descriptions of the code, and one step between them:

- `StripeApi` (`src/stripe_api.rs`) is what Stripe declares, without saying how it looks in Rust.
- `RustApi` (`src/rust_api.rs`) is the Rust that will be generated: every struct, enum, field and type.

In both, every declaration is an item with an `ItemId`, and types refer to each other only by ID. An item keeps its ID
when it is lowered. The `StripeApi` never changes once it is parsed. Lower builds the `RustApi`, Merge and Box change
it, and the stages after them only read it:

| Stage | Code | Decides |
|---|---|---|
| Parse | `parse/` | What the spec declares, including details it leaves to be guessed, like currencies and ID types. Drops components that no request or event leads to. |
| Lower | `lower/` | The Rust declaration of every item that is used, including the names of fields, variants and requests, and how the options of an enum are told apart. Applies overrides. |
| Merge | `merge.rs` | Which types within a component are the same and become one, and what that one is called. |
| Box | `boxing.rs` | Which fields hold a `Box`, so that no type contains itself. |
| Analyze | `analyze.rs` | Which items are sent or received, and which can be `Copy` or `Eq`. |
| Name | `names.rs` | The names of all other types, after where they were found in the spec. |
| Place | `place/` | The crate of every component, the file and visibility of every item, and the resulting crate dependencies. |
| Print | `print/` | Only how things are written, including how modules declare and export each other. |

`Definitions::build` in `src/definitions.rs` runs everything before Place, and `CodeGen::new` in `src/codegen.rs` runs
Place.

### Where changes belong

- **How something looks in Rust**: `lower/`. Boxing, traits, crate dependencies and printing follow from the
  `RustType` chosen there.
- **Merging more types**: `merge.rs`. `Shape` is what has to match, and `merged_name` decides whether matching items
  mean the same thing.
- **Different crates or files**: `place/`. Moving a type does not rename it.
- **A public name for the type of one request parameter**: `lower/overrides.rs`.

### Legacy behavior

Three pieces exist only so that the output does not change, and are marked as legacy in the code. The first two can be
deleted and the third replaced without affecting other code, but each of these changes the public API:

- `LegacyLabels` in `merge.rs` stops identical types from being merged when the names or docs of their nested types
  differ. Without it, about 20% of all types are merged with another.
- `type_traits` in `analyze.rs` treats a `HashMap` as never being `Eq`, so types containing one do not derive it.
- `place/crate_inference.rs` chooses the same crates for requests as before, partly by comparing the names of
  components. Placing types by what uses them would not need it.

## Crate organization

Stripe's models refer to each other in cycles, which crates cannot do. Types that another crate needs are therefore
written to `async-stripe-shared`, while requests stay in the crate for their part of the API, each behind a feature.
That crate also reexports the shared types of its components, so users do not need to know where a type is written.

`gen_crates.toml` lists the crates and which packages or components of the spec belong to them. Everything it leaves
out is placed automatically. `crate_info.md` in the repository root shows the result.

The manifest of `async-stripe-webhook` is handwritten, so a new feature gate in its generated code also needs a
matching dependency and feature there.
