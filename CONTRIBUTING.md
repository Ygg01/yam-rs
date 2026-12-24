# Coding

## Getting started

1. Fork the repo and create your branch from `master`.
2. Run `git submodule update --init` to ensure that test cases are pulled it. This needs to be done rarely since the test cases are not
   changing .
3. If adding code, add tests that fail if the newly added code wouldn't be there.
4. If changing API, update the documentation and examples accordingly.

### Note on PRs

I'll try to respond in 24-72h but be patient, it's not my full-time job. All PRs will be squashed into and merged into the `master` branch.

### Considerations

- Keep dependencies to a minimum.
- No C dependencies
- Must work on at least Windows, macOS, and Linux (including with their line endings).

### Additional tools

For testing it's suggested to use `cargo nextest run && cargo test  --all --doc`
because during tests a case can sometimes `TIMEOUT`. These cases are nicely addressed by `nextest`.

#### Nextest

To install [cargo-nextest](https://github.com/nextest-rs/nextest/tree/main/cargo-nextest) visit the previous link. You can install from
source for your OS or you can install it from source run using:

```sh
cargo install --locked cargo-nextest
```

#### Semver Check & Docs-rs

To prepare for deployment ensure you have [Cargo Semver checks](https://lib.rs/crates/cargo-semver-checks)
and [Cargo Docs-rs](https://lib.rs/crates/cargo-docs-rs)
First one checks for semver-hazards, helping avoid wrong semver. Latter enables docs.rs-like rendering of documentation.

To install them run these two commands or check their README.md included above.

```shell
cargo install cargo-docs-rs
cargo install cargo-semver-checks --locked
```

## LLM and AI policy

I don't welcome nor reject any AI generated code or PRs. This stance may change
if the LLM code becomes uncopyrightable, but this project uses a very public license.

It's a tool, but at the end of the day it's your responsibility. If I have questions I'll expect **YOU** (the submitter) to answer it, not
your AI. If you submit LLM response without me asking for it, it will be grounds for closing the PR or worse.

