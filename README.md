[![Fjell Logging · Rust. Trace application operations.](https://raw.githubusercontent.com/fjellgrunn/.github/852d51c72c2be6148576036a765d66b113c54f45/art/rust-logging.jpg)](https://getfjell.com/logging.html?language=rust)

[Field guide](https://getfjell.com/logging.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-logging) · [Connections](https://getfjell.com/architecture.html?language=rust#part-logging) · [Playbook](https://github.com/fjellgrunn/rust-logging/blob/d1687c7cae0b01e9143d5eb0c73eff31b743f9d8/docs/playbooks.md) · [For agents](https://getfjell.com/agents.html)

# Fjell logging for Rust

> Trace an operation using its name and outcome. Exercise failure with synthetic records and check that private fields stay out of the output.

**Source preview · Rust 1.89+ · Apache-2.0**

Small, typed operation events for Fjell readers and stores.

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
- Related Fjell dependencies in this language — No Fjell prerequisites.
- The [component guide](https://getfjell.com/logging.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-logging)
