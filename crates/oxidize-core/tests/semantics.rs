use oxidize_core::translate;

#[test]
fn rejects_ambiguous_or_unsupported_input_atomically() {
    for (src, code) in [
        ("print(", "OX001"),
        ("from math import sqrt", "OX110"),
        ("import csv", "OX110"),
        ("class User:\n    pass", "OX111"),
        ("print(missing)", "OX201"),
        ("for i in range(1, 2, 0):\n    print(i)", "OX100"),
        ("print('Rust'[::0])", "OX100"),
        ("print(2 ** -1)", "OX100"),
        ("x = 1\nif True:\n    x = 'a'", "OX100"),
        ("a = [1]\nb = a\na = [3]", "OX300"),
        ("a = [1]\nb = a\nfor i in b:\n    a[0]=2", "OX100"),
        ("x += 1", "OX201"),
        ("print(1 or 'other')", "OX100"),
        ("for n in range(0):\n    print(n)\nprint(n)", "OX201"),
    ] {
        let result = translate(src);
        assert_eq!(result.diagnostics.len(), 1, "{src}");
        assert_eq!(result.diagnostics[0].code, code, "{src}");
        assert!(
            result.rust.is_empty() && result.prediction.is_none() && result.mappings.is_empty()
        );
    }
}
#[test]
fn chained_input_is_evaluated_once() {
    let t = translate("print(1 < int(input()) < 9)");
    assert!(t.diagnostics.is_empty());
    assert_eq!(t.rust.matches("py_input(\"").count(), 1);
    assert_eq!(t.prediction, None);
}
#[test]
fn bounded_predictions() {
    for src in [
        "print('Rust' * 900000000)",
        "print(2**80)",
        "print([n for n in range(0,999999999,2)])",
        "def f(n: int) -> int:\n    return f(n+1)\nprint(f(1))",
    ] {
        let t = translate(src);
        assert!(t.diagnostics.is_empty(), "{:?}", t.diagnostics);
        assert!(t.prediction.is_none(), "{src}");
    }
}
#[test]
fn scalar_shadowing_and_lazy_values() {
    let t = translate("x=1\nx=True\nif x:\n    print(0 and [1][4], 1 or [1][4])");
    assert!(t.rust.contains("let x: bool = true"));
    assert_eq!(t.prediction.as_deref(), Some("0 1\n"));
}
#[test]
fn early_return_spans_and_recursive_prediction() {
    let t = translate(include_str!("../../../examples/recursion.py"));
    let early = &t.mappings[1];
    assert_eq!((early.python.start.line, early.python.end.line), (2, 3));
    assert_eq!((early.rust.start.line, early.rust.end.line), (2, 4));
    assert_eq!(t.prediction.as_deref(), Some("120\n"));
}
