use oxidize_core::translate;

#[test]
fn colon_preserves_comments_and_unicode() {
    let src = "items = [2,3]\nfor 数 in items  # note\n    print(数)\n";
    let error = translate(src).diagnostics.remove(0);
    let hint = error.hint.unwrap();
    assert_eq!(hint.label, "Missing colon");
    assert_eq!((hint.at.line, hint.at.column), (2, 15));
    assert_eq!(hint.insert, ":");
    assert_eq!(error.span.start.column, 10);
}
#[test]
fn only_unambiguous_repairs() {
    for (src, ch) in [
        ("x = [1, 2", "]"),
        ("print('😀'", ")"),
        ("if True\n    print(2)", ":"),
        ("def f(x)\n    return x", ":"),
    ] {
        let error = translate(src).diagnostics.remove(0);
        assert_eq!(error.hint.expect(src).insert, ch);
    }
    for src in [
        "x = ((",
        "print(]",
        "for in values\n    print(3)",
        "def f():\n    yield 3",
    ] {
        assert!(translate(src).diagnostics[0].hint.is_none())
    }
}
