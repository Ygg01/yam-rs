# `yam-core` v0.1.0

Initial yam-core creation.

# `yam-core` v0.1.1

Switched to new saphyr-rs parser implementation.

# `yam-core` v0.1.2 (yanked)

Switched license from dual MIT or LGPL to just LGPL.

# `yam-core` v0.2.0

Adds `Yaml` as intermediate representation you can serialize from and to.
Separates `yam-parser` into a new crate.

# `yam-core` v0.3.0

- Bump to new version of dependencies.
    - Especially the yanked [`serde_core`] dependencies.
- Fix problems with generating docs.rs page.
- Add error on missing docs.
- Renames:
    - `YamlWriter` -> `YamWriter`
    - `YamlEmitter` -> `YamEmitter`
    - `YamlSerializer` -> `YamSerializer`
    - `YamlFormatter` -> `YamFormatter`
- Visibility changes:
    - `YamIterDeserializer` is now `pub` instead of `pub(crate)`.
- Moves:
    - `YamFormatter` from `prelude/serde.rs` into `prelude/mod.rs`
    - `FlowStyle` from `serde/ser.rs` into `prelude/mod.rs`
    - `YamlStyle` from `serde/ser.rs` into `prelude/mod.rs`
    - `NullFormat` from `src/serde/mod.rs` into `prelude/mod.rs`

# `yam-core` v0.3.1

- Reexports `YamParser` and `ScalarType` to be usable without mixing crates.