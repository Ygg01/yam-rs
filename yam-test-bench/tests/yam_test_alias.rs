use yam_core::prelude::{YamLoader, Yaml, YamlDocAccess};
use yam_parser::YamParser;

const ALIAS_SCALAR_IN_MAP: &str = r#"
- &x a
- *x : *x"#;
#[test]
fn test_alias_scalar() {
    let mut loader = YamLoader::configure_alias_max(20);
    let doc: Yaml = loader.load_single(ALIAS_SCALAR_IN_MAP).unwrap();
    assert!(doc[1].is_mapping());
    assert_eq!(doc[1]["a"], "a");
}

const INVALID_EXPANSION: &str = r#"
- &x a
- *x "#;
#[test]
fn test_alias_limit_scalar() {
    let mut loader = YamLoader::configure_alias_max(0);
    let mut parser = YamParser::new_from_str(INVALID_EXPANSION);
    let doc: Yaml = loader.load_single_from_parser(&mut parser).unwrap();
    assert!(doc[1].is_bad_value());
}

const BILLION_LAUGHS: &str = r#"
a: &a ["lol","lol","lol","lol","lol","lol","lol","lol","lol","lol"]
b: &b [*a,*a,*a,*a,*a,*a,*a,*a,*a,*a]
c: &c [*b,*b,*b,*b,*b,*b,*b,*b,*b,*b]
d: &d [*c,*c,*c,*c,*c,*c,*c,*c,*c,*c]"#;

#[test]
fn test_billion_laughs() {
    let doc = Yaml::load_single(BILLION_LAUGHS).unwrap();
    let d = &doc["d"];
    assert!(d.is_sequence());
    assert!(d[0].is_bad_value());
    assert!(d[1].is_bad_value());
}

const MAP_ALIAS: &str = r#"
a: &a { "x": "y"}
b: &b [*a,*a,*a,*a,*a,*a,*a,*a,*a,*a]
"#;

#[test]
fn test_mapped_node() {
    let doc = Yaml::load_single(MAP_ALIAS).unwrap();
    let b = &doc["b"];
    assert!(b.is_sequence());
    assert!(b[0].is_mapping());
}

const UNKNOWN_ALIAS: &str = r#"
a: &a { "x": "y"}
---
b: *a
"#;

#[test]
fn test_non_existent_alias() {
    let doc: Vec<Yaml> = Yaml::load_all(UNKNOWN_ALIAS).unwrap();
    let b = &doc[1]["b"];
    assert!(b.is_bad_value());
}
