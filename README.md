Yam
-----
[![codecov](https://codecov.io/gh/Ygg01/yam-rs/graph/badge.svg?token=DL7THX98KW)](https://codecov.io/gh/Ygg01/yam-rs)

This project provides a [saphyr-rs](https://github.com/saphyr-rs/saphyr) derived/forked YAML parser and serde
integration. It implements the [YAML 1.2.2](https://yaml.org/spec/1.2.2/) compliant parser. It passes
the [YAML 1.2.2](https://yaml.org/spec/1.2.2/) test suite.

## Why use it?

- You need a `no_std` zero-copy YAML parser
- With few dependencies (currently `yam-parser` only needs `fearless_simd` and its `libm` dependency)
- With spans and comment support (see `comment` feature in `yam-core` and `yam-parser`).
- If you need to serialize structs to and from YAML (use `serde` feature) with minimal dependencies (only uses
  `serde_core` and `unicode-segmentation`)

## Why not use it?

- You need to parse YAML in 1.1 mode.
- If you need to serialize complex graphs, aliases and circular references using references.
- You need precise whitespace AST handling, for formatting.

# Installation & Usage

To add yam to your project

```sh 
cargo add yam-core
```

# Examples

## Serde usage

By default, the `serde` functionality is turned on so a converting YAML to an object can be as simple as declaring a
structure to `#[derive(Serialize, Deserialize)]` and importing with `from_str` method using `use yam_core::from_str;`.

For full example check [`serde_example`](https://github.com/Ygg01/yam-rs/tree/master/yam-core/examples/serde_example.rs)
or check the code below:

```rust
extern crate yam_core;

use serde::{Deserialize, Serialize};
use yam_core::{from_str, to_string};

#[derive(Serialize, Deserialize, Debug)]
pub struct Person {
  pub name: String,
  pub age: i32,
  pub email: Option<String>,
}

const PERSONS: &str = r#"
- name: Adam Smith
  age: 31
  email: asmith@example.com
- name: Mark Jones
  age: 21
"#;

fn main() {
  let parse: Vec<Person> = from_str(PERSONS).unwrap();
  println!("{:#?}", parse[0]);
  let string = to_string(&parse[0]).unwrap();
  println!("{}", string);
}

```

To convert Person into Yaml, import with `ues yam_core::to_string;`. Note that due to YAML specific formatting, input
and
output aren't guaranteed to look identical buta round trip `from_str` -> `to_string` -> `from_str` should result in same
structure for a given `Serializable` type.

## Parsing example

This example creates a simple Yaml string. Parses it and pulls out elements using indexes.

```rust
extern crate yam_core;

use yam_core::prelude::*;

fn main() {
    let yaml_str = "{a: b, c: d}";

    if let Ok(yaml) = Yaml::load_single(yaml_str) {
      let b = &yaml["a"];
      let d = &yaml["c"];
      assert_eq!(b, &"b");
      assert_eq!(d, &"d");
    }
}
```

### Line by line play

Line `let yaml_str = "{a: b, c: d}";` creates a Yaml flow map with two entries as a string.

It's loaded using `Yaml::load_single` and parsed into a `Yaml` struct. `load_single` returns a `Result<Yaml, Error>` while a `load_from`
returns a `Result<Vec<Yaml>, Error>` which is unnecessary for this example.

To access the individual fields, `yaml["a"]` and `yaml["c"]` are used to get the `YamlData`. Since YamlData implements `PartialEq` you can
compare it to value directly.`

## Emitter example

Creates simple Yaml model and dump it to a string.

```rust
extern crate yam_core;

use yam_core::prelude::{Yaml, YamlEmitter};

fn main() {
    let mut string = String::new();
    let mut emitter = YamlEmitter::new(&mut string);

    let yaml = Yaml::from(vec![(vec![1, 2], 1), (vec![1, 3], 2)]);
    if emitter.dump(&yaml).is_ok() {
        println!("{}", string);
    }
}
```

### Line by line play

In line `let mut emitter = YamlEmitter::new(&mut string);` a string is used as the output for the emitter.

In line `let yaml = Yaml::from(vec![(vec![1,2], 1), (vec![1,3], 2)]);` a vector of tuples is used to create a `Yaml` mapping.

And lines ensure we only print on success.

```rust
if emitter.dump(&yaml).is_ok() {
    println!("{}", string);
}
```



we print all `Event`s as they come.

# Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md)

# Credits

This crate takes a lot of code from saphyr-rs. So many thanks to Ethiarc and ChenYuheng for their work on saphyr-rs.
They are mentioned under [License folder](yam-parser/.license).

# License

Licensed under

- GNU Lesser General Public License, Version 3.0 (LICENSE-LGPL or https://opensource.org/license/lgpl-3-0)
at your option.