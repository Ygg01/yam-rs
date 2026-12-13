use yam_core::prelude::{YamLoader, Yaml, YamlDocAccess};

const ALIAS_SCALAR_IN_MAP: &str = r#"
- &x a
- *x : *x"#;
#[test]
fn test_alias_scalar() {
    let mut loader = YamLoader::<Yaml>::configure_alias_max(20);
    let doc = loader.load_single_doc(ALIAS_SCALAR_IN_MAP).unwrap();
    assert!(doc[1].is_mapping());
    assert_eq!(doc[1]["a"], "a");
}

const INVALID_EXPANSION: &str = r#"
- &x a
- *x "#;
#[test]
fn test_alias_limit_scalar() {
    let mut loader = YamLoader::<Yaml>::configure_alias_max(0);
    let doc = loader.load_single_doc(INVALID_EXPANSION).unwrap();
    assert!(doc[1].is_bad_value());
}

const BILLION_LAUGHS: &str = r#"
a: &a ["lol","lol","lol","lol","lol","lol","lol","lol","lol","lol"]
b: &b [*a,*a,*a,*a,*a,*a,*a,*a,*a,*a]
c: &c [*b,*b,*b,*b,*b,*b,*b,*b,*b,*b]"#;

#[test]
fn test_billion_laughs() {
    let doc: Yaml = YamLoader::load_single(BILLION_LAUGHS).unwrap();
    let c = &doc["c"];
    assert!(c.is_bad_value());
}
