# `yam-core` v0.1.0
Initial yam-core creation. 

# `yam-core` v0.1.1
Switched to new saphyr-rs parser implementation.

# `yam-core` v0.1.2 (yanked)
Switched license from dual MIT or LGPL to just LGPL.

# `yam-core` v0.2.0 

Adds `Yaml` as intermediate representation you can serialize from and to.
Separates `yam-parser` into a new crate.


# `yam-core` v0.2.1
- Bump to new version of dependencies.
    - Especially the yanked [`serde_core`] dependencies.
- Fix problems with generating docs.rs page.
- Add error on missing docs.
- Renames:
    - `YamlWriter` -> `YamWriter`
    - `YamlEmitter` -> `YamEmitter`
    - `YamlSerializer` -> `YamSerializer`
- Visibility changes:
    - `YamIterDeserializer` is now `pub` instead of `pub(crate)`.
- Moves:
   - `YamEmitter`
