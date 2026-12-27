use oxidize_core::translate;

#[test]
fn decimal_regression() {
    let result = translate(include_str!("../../../examples/numbers.py"));
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    assert!(result.rust.contains("let height: f64 = 178.5;"));
    assert!(result.rust.contains("let age: i64 = 22;"));
    assert_eq!(
        result.prediction.as_deref(),
        Some("Ashwin nair\n22\n178.5\n200.5\nTrue\n4.5\n")
    );
}

#[test]
fn mixed_arithmetic() {
    let t = translate("x = -1.25\ny = .5\nz = 2 * x - y\nprint(z)\nprint(2.0 + 3)");
    assert_eq!(t.prediction.as_deref(), Some("-3.0\n5.0\n"));
    assert!(!translate("x = 3 / 0").diagnostics.is_empty());
}
