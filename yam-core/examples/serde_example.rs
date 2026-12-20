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
