# atto-help.rs

Rust command-reference tooling for AttoLang. The [CLI specification](https://github.com/atto-lang/atto-cli-spec.md) is the contract authority; [atto-cli](https://github.com/atto-lang/atto-cli) is the launcher. Documentation must distinguish source-observed interfaces, proposals and qualified releases. Follow [organization governance](https://github.com/atto-lang/.github/blob/main/AGENTS.md).

## Candidate usage

```sh
cargo test --locked
cargo test --locked --release
cargo run --locked
cargo run --locked -- check
cargo run --locked -- format
cargo run --locked -- --help
```

The dependency-free Rust executable `atto-help` lists the embedded, sorted TSV command registry; one exact command selects one row. Each row is labeled `source` (observed launcher parser), `extension` (child owns its parser), or `proposal` (not an implemented route). Exit 0 means documentation was printed, not that the documented operation is available. Unknown names, additional arguments or invalid registry data exit 2, with diagnostic stderr and empty stdout. No child executable, installation, network request, or guest execution occurs. This tool is not yet integrated as `atto help`.

The initial registry covers 22 launcher commands and proposals. Shared typed backend, profile and permission flags are expanded for the applicable commands; runtime enforcement and backend parity are not implied. Extension-specific nested commands are not yet exhaustively enumerated. Source baseline and historical contracts: [CLI spec #6](https://github.com/atto-lang/atto-cli-spec.md/pull/6), [launcher #70](https://github.com/atto-lang/atto-cli/pull/70). The embedded snapshot now matches [canonical usage registry candidate](https://github.com/atto-lang/atto-cli-spec.md/blob/6eb4cf932b4cfe11b2d7c7adb1924bdf93ca82d7/registry/commands-v1.tsv), blob `0ec57516fe14d95636cf89812fb60961bbeda8d3`. It remains a usage snapshot rather than a complete typed option schema. Clap's existing help subcommand is source-observed; this separate executable is not yet integrated.

## Qualification

Require a versioned spec revision, generated command and option metadata, component parser comparison and direct/launcher equivalence before release registration. Existing source aliases and command-specific exit semantics must not be changed by help. Proposed and unsupported features must never be rendered as qualified. Local Rust execution not yet verified; CI results must include actual steps.

## Standard component layout

The reusable registry stays in `src/lib.rs`; `cli/src/main.rs` is the only CLI implementation. The root compatibility target and separate `cli/Cargo.toml` both use that source. Run `cargo test --locked` and `cargo test --manifest-path cli/Cargo.toml --locked`; build the standalone with `cargo build --manifest-path cli/Cargo.toml --locked`. `install` and `docs` are explicitly proposed, not available launcher routes. No package distribution or MCP registration is authorized by the descriptors.

## Canonical snapshot drift gate

With an independently verified checkout of the pinned spec revision, run:

```sh
ATTO_CANONICAL_REGISTRY=/absolute/path/to/spec/registry/commands-v1.tsv cargo test --locked --test registry_sync exact_canonical_checkout -- --ignored --exact
```

The gate requires exact bytes, parses both snapshots, rejects missing or invalid input and never fetches private source. The regular suite checks 66 valid row mutations (deletion, status change, usage change), malformed input and bounds. Independent finite model: 1023 worlds, 15258 assertions passed across exact registry equality, lookup and documentation projection. Rust execution still pending. The hand-written CLI parser remains migration debt under the canonical flags-2-env requirement; no new CLI flag parser is introduced by this gate.

The `check` row now includes a separate restricted alternative for the merged [portable diagnostic profile](https://github.com/atto-lang/atto-cli/pull/65). It requires an explicit absolute trusted compiler with default runtime-only policy; the ordinary check permissions, compiler prefix and build-profile flags must not be combined with this alternative. No automatic backend discovery or guest qualification is implied.
