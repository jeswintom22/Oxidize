use oxidize_core::translate;
#[test]
fn typed_ordered_and_duplicate_keys() {
    let t =
        translate("scores={'z':1,'x':2,'z':10}\nprint(scores['z']+2, len(scores))\nprint(scores)");
    assert!(
        t.rust.contains("HashMap::from")
            && !t.rust.contains("PyValue")
            && !t.rust.contains("PyDict")
    );
    assert_eq!(t.prediction.as_deref(), Some("12 2\n{'z': 10, 'x': 2}\n"));
    let t = translate("print({'a':'old','b':True,'a':4})");
    assert!(t.rust.contains("PyValue"));
    assert_eq!(t.prediction.as_deref(), Some("{'a': 4, 'b': True}\n"));
}
