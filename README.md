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

The initial registry covers 21 launcher commands and proposals. Shared typed backend, profile and permission flags are expanded for the applicable commands; runtime enforcement and backend parity are not implied. Extension-specific nested commands are not yet exhaustively enumerated. Source baseline and historical contracts: [CLI spec #6](https://github.com/atto-lang/atto-cli-spec.md/pull/6), [launcher #70](https://github.com/atto-lang/atto-cli/pull/70). This embedded snapshot is not generated from the canonical spec yet.

## Qualification

Require a versioned spec revision, generated command and option metadata, component parser comparison and direct/launcher equivalence before release registration. Existing source aliases and command-specific exit semantics must not be changed by help. Proposed and unsupported features must never be rendered as qualified. Local Rust execution not yet verified; CI results must include actual steps.

## Standard component layout

The reusable registry stays in `src/lib.rs`; `cli/src/main.rs` is the only CLI implementation. The root compatibility target and separate `cli/Cargo.toml` both use that source. Run `cargo test --locked` and `cargo test --manifest-path cli/Cargo.toml --locked`; build the standalone with `cargo build --manifest-path cli/Cargo.toml --locked`. `install` is explicitly proposed, not an available launcher route. No package distribution or MCP registration is authorized by the descriptors.
