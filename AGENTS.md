# Using fjell-logging 0.1.0-alpha.1 with an agent

A useful operational record describes what happened at a boundary without carrying the Item itself.

**Read first.** Open [FJELL_AGENT.json](FJELL_AGENT.json) beside this file. Check `distribution` against the application before selecting `Operation`, `Outcome`, `emit`. This source preview uses pinned Git revisions. Check the exact commit before relying on an API or feature.

Pass only the typed operation and outcome labels. Capture the host logger in the test harness and inspect the final rendered event. Keep the application's error context separate.

**Skip it when appropriate.** An existing application logger with an enforced field allowlist and adequate tests may already satisfy the requirement.

**First test.** Search the serialized events for the synthetic value, nested exception text and a raw key. All three must be absent, including on the failure path.

Choose the [API references](agent/api.md), [integration guide](agent/use.md), [verification steps](agent/verify.md) or [task instructions](agent/SKILL.md). Use the source instructions only in a matching checkout. This guidance grants no access or permission to change a service.

---

## Working in the source repository

The following project notes apply to the source checkout. Some commands and links refer to tests or tools omitted from installed packages. Check the cited revision before comparing results.

# Fjell logging for Rust

Work in `src/lib.rs` and its tests. Keep changes within this component. Only accept the fixed operation and outcome enums. Do not log arbitrary strings.

Read [the playbooks](docs/playbooks.md) and the public API in [README.md](README.md).
Use Rust 1.89+. Keep direct Fjell dependencies pinned to reviewed commits. Do not
introduce a dependency on the integration package or reach into a sibling working tree.
Exercise failure paths with synthetic data in a disposable environment. Keep credentials
and real customer data out of code, fixtures, logs and test output.

Add a failing regression for the smallest relevant input, implement the fix and run
the commands below. Report revisions, enabled features, backend versions, skipped
checks and residual risks. Publishing and deployments are separate tasks.

```sh
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```
