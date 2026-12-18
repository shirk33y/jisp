use super::repl_step;

#[test]
fn language_tour_matches_repl_output() {
    let tour = include_str!("../../../docs/guides/language-tour.md");
    let mut blocks = tour.split("```").skip(1).step_by(2).peekable();
    assert!(blocks.peek().is_some(), "missing language tour examples");

    let mut state = String::new();
    while let Some(input) = blocks.next() {
        let source = input.strip_prefix("lisp\n").expect("expected REPL input");
        let expected = blocks
            .next()
            .and_then(|block| block.strip_prefix("text\n"))
            .expect("expected REPL output after each example");

        let mut output = String::new();
        for line in source.lines() {
            let (next, value) = repl_step(&state, line).expect(line);
            state = next;
            if let Some(value) = value {
                output.push_str(&value);
                output.push('\n');
            }
        }
        assert_eq!(output, expected, "REPL input: {source}");
    }
}
