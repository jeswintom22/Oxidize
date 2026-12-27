use oxidize_core::translate;

#[test]
fn mixed_index_and_value() {
    let input =
        "details=[\"Ashwin Nair\", 22, 179]\n\nfor i in range (len(details)):\n    print(i)";
    let t = translate(input);
    assert!(t.diagnostics.is_empty(), "{:?}", t.diagnostics);
    assert_eq!(t.prediction.as_deref(), Some("0\n1\n2\n"));
    assert_eq!(t.mappings[2].python.start.line, 4);
    let values = translate(&input.replace("print(i)", "print(details[i])"));
    assert_eq!(values.prediction.as_deref(), Some("Ashwin Nair\n22\n179\n"));
    assert!(values.rust.contains("enum PyValue"));
}
#[test]
fn control_and_limits() {
    let t=translate("x=0\nfor n in range(1, 20):\n    if n == 3:\n        continue\n    if n > 5:\n        break\n    x += n\nprint(x)");
    assert_eq!(t.prediction.as_deref(), Some("12\n"));
    let infinite = translate("while True:\n    continue");
    assert_eq!(infinite.prediction, None);
    for source in [
        "a = [2]\nfor n in a:\n    a.append(n)",
        "a=[]\na.append()",
        "if 1:\n    print(missing)",
        "x=1\nif True:\n    x=True",
    ] {
        assert!(!translate(source).diagnostics.is_empty(), "{source}")
    }
}
#[test]
fn conditional_and_interpolation() {
    let t = translate("x = -5\nlabel = 'odd' if x % 2 == 1 else 'even'\nprint(f'{x} is {label}')");
    assert_eq!(t.prediction.as_deref(), Some("-5 is odd\n"));
}
