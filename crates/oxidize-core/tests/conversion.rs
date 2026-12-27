use oxidize_core::translate;
const EXAMPLE: &str = include_str!("../../../examples/borrowing.py");

#[test]
fn borrowing() {
    let t = translate(EXAMPLE);
    assert!(t.diagnostics.is_empty());
    assert_eq!(t.prediction.unwrap(), "50\n[12, 18, 20]\n");
    let m = &t.mappings[3];
    assert_eq!((m.python.start.line, m.rust.start.line), (5, 7));
    assert!(m.explanation.contains("slice"));
    assert_eq!(t.memory[0].steps, [2, 1, 3]);
    assert!(t.rust.contains("let result = total(&scores);"))
}
#[test]
fn edit_and_remap() {
    let changed = format!(
        "\n\n{}",
        EXAMPLE
            .replace("20", "25")
            .replace("scores", "点数")
            .replace("total", "tally")
            .replace("result", "answer")
    );
    let t = translate(&changed);
    assert_eq!(t.prediction.unwrap(), "55\n[12, 18, 25]\n");
    assert!(t.rust.contains("tally(&点数)"));
    assert_eq!(t.mappings[3].python.start.line, 7);
    assert_eq!(t.memory[0].after[2], "25");
    assert_eq!(t.memory[0].result, "answer")
}
#[test]
fn errors_are_atomic() {
    for (src, line) in [
        ("n = 3\nprint(", 2),
        ("def f(x: int) -> int:\n    yield x", 2),
        ("a = [1]\nb = a\nprint(a)", 3),
        ("a = [1, [2]]", 1),
        (
            "def f(x: list[int]) -> int:\n    x.clear()\n    return 2",
            2,
        ),
        ("x = 1\npass", 2),
        ("print(9223372036854775808)", 1),
    ] {
        let t = translate(src);
        assert_eq!(t.diagnostics[0].span.start.line, line, "{src}");
        assert!(t.rust.is_empty() && t.mappings.is_empty() && t.prediction.is_none())
    }
}
#[test]
fn utf16_and_multiline() {
    let t = translate("print('😀'); x = [\n  2,3\n]\nprint(x)");
    assert_eq!(t.mappings[1].python.start.column, 14);
    assert_eq!(t.mappings[1].python.end.line, 3);
    assert_eq!(t.prediction.unwrap(), "😀\n[2, 3]\n")
}
#[test]
fn ownership_events() {
    let t = translate(include_str!("../../../examples/mutable.py"));
    assert!(t.rust.contains("let mut scores") && t.rust.contains("add_bonus(&mut scores)"));
    assert_eq!(t.memory[0].kind, "mutable");
    assert_eq!(t.memory[0].after.len(), 4);
    let m = translate(include_str!("../../../examples/move.py"));
    assert_eq!(m.memory[0].kind, "move");
    assert!(!m.rust.contains("clone"));
}
#[test]
fn scalar_and_empty_list() {
    let t = translate("a = []\na.append(3)\nb = len(a) * (sum(a) + 2)\nprint(b)");
    assert_eq!(t.prediction.unwrap(), "5\n")
}
