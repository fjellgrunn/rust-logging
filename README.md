# fjell-logging · Rust

Records an operation and outcome using a fixed vocabulary. Keep IDs, paths and record contents out of the event.

[Source preview 0.1.0-alpha.1](https://github.com/fjellgrunn/rust-logging/tree/d1687c7cae0b01e9143d5eb0c73eff31b743f9d8) · [Tests](tests) · [Integration checks](docs/playbooks.md)

## Record the outcome of a read

Record the operation and its result, for example a successful lookup or a missing record. Check that the exported event omits the account ID, requested key and stored value. Decide in the host how a failed log sink affects an operation.

**Public API** · `Operation`, `Outcome`, `emit`

## Install in an application

Use Rust 1.89 or later with Git. Add this line under `[dependencies]` in `Cargo.toml`.

```toml
fjell-logging = { git = "https://github.com/fjellgrunn/rust-logging", rev = "d1687c7cae0b01e9143d5eb0c73eff31b743f9d8" }
```

[API reference](https://getfjell.com/logging.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-logging) · [Dependencies](https://getfjell.com/architecture.html?language=rust#part-logging)

## Implementation details

Emit just an operation and outcome. The vocabulary is closed so that a key, path,
payload, token or backend exception cannot become a log field. The application chooses
the sink and log level. This component never installs a global logger.

## Try this checkout

```sh
cargo test --locked --all-features
```

```rust
use fjell_logging::{Operation, Outcome, emit};

fn main() {
    emit(Operation::Create, Outcome::Duplicate);
}
```

## Component boundary

- Cargo crate `fjell-logging` exposes `fjell_logging`. See the [implementation](src/lib.rs) and [contract tests](tests).
- Related libraries · No Fjell prerequisites.
- The [component guide](https://getfjell.com/logging.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-logging)
