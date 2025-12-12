use std::io::Write;
use std::process::{Command, Stdio};

fn run(args: &[&str], input: &[u8]) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_sifr-query"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Err(error) = child.stdin.take().unwrap().write_all(input) {
        assert_eq!(
            error.kind(),
            std::io::ErrorKind::BrokenPipe,
            "stdin write failed: {error}"
        );
    }
    child.wait_with_output().unwrap()
}

fn assert_failure(args: &[&str], input: &[u8], message: &str) {
    let output = run(args, input);
    assert_eq!(
        output.status.code(),
        Some(2),
        "args={args:?}, output={output:?}"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(message), "args={args:?}, stderr={stderr}");
    assert!(!stderr.to_lowercase().contains("panicked"), "{stderr}");
}

#[test]
fn malformed_empty_ragged_and_numeric_inputs_exit_two() {
    assert_failure(&[], b"a,b\n\"unterminated,1\n", "unterminated quoted field");
    assert_failure(&[], b"a,b\n\"closed\"junk,1\n", "expected a comma");
    assert_failure(&[], b"", "empty input");
    assert_failure(&[], b"\n", "empty CSV header");
    assert_failure(
        &["filter", "b", "=", "1"],
        b"a,b\n1\n",
        "record has 1 fields",
    );
    assert_failure(&[], b"a,b\n\xff,1\n", "valid UTF-8");
    let oversized = [
        b"a\n".as_slice(),
        vec![b'x'; 1024 * 1024 + 1].as_slice(),
        b"\n",
    ]
    .concat();
    assert_failure(&[], &oversized, "field exceeds 1048576 bytes");
    assert_failure(&["top", "1", "b"], b"a,b\n1,oops\n", "finite number");
    assert_failure(&["top", "1", "b"], b"a,b\n1,NaN\n", "finite number");
    assert_failure(
        &["group-by", "b", "sum"],
        b"a,b\n1,not-a-number\n",
        "finite number",
    );
    assert_failure(
        &["group-by", "b", "sum"],
        b"a,b\n1,1e999\n",
        "finite number",
    );
    assert_failure(
        &["group-by", "b", "sum"],
        b"a,b\n1,1e308\n1,1e308\n",
        "numeric overflow",
    );
}

#[test]
fn bad_arguments_and_io_failures_do_not_panic() {
    assert_failure(&["top", "-1", "a"], b"a\n1\n", "non-negative integer");
    assert_failure(
        &["top", "184467440737095516160", "a"],
        b"a\n1\n",
        "non-negative integer",
    );
    assert_failure(
        &["filter", "a", "bogus", "1"],
        b"a\n1\n",
        "unknown filter operator",
    );
    assert_failure(&["filter", "a", ">", "word"], b"a\n1\n", "finite number");
    assert_failure(&["group-by", "a", "median"], b"a\n1\n", "unknown aggregate");
    assert_failure(&["count", "select", "a"], b"a\n1\n", "final command");
    assert_failure(&["select", "a,,b"], b"a,b\n1,2\n", "non-empty");
    assert_failure(&["select", "missing"], b"a,b\n1,2\n", "unknown column");
    assert_failure(&["definitely-does-not-exist.csv"], b"", "cannot read");
    assert_failure(&["input.csv", "filter", "a"], b"", "missing operator");
}

#[test]
fn valid_cli_operations_preserve_csv_and_order() {
    let input = b"id,note,value\nfirst,\"a,b\",3\nsecond,\"x\r\ny\",1\nthird,\"a\"\"b\",3\n";
    let output = run(&["filter", "value", ">=", "1", "top", "2", "value"], input);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        output.stdout,
        b"id,note,value\nfirst,\"a,b\",3\nthird,\"a\"\"b\",3\n"
    );
    let output = run(&["count"], input);
    assert!(output.status.success());
    assert_eq!(output.stdout, b"3\n");
}

#[test]
fn markdown_cells_survive_backslashes_against_a_commonmark_decoder() {
    // Regression: the writer escaped '|' but not the '\' in front of it, so a
    // field containing a backslash immediately before a pipe emitted `\\|`.
    // A GFM table then decodes that as a literal '\' plus a real delimiter and
    // splits one field across two columns, corrupting the table shape.
    // Backslash and pipe are not CSV metacharacters, so this needs no quoting:
    // the fields are exactly `plain`, `a|b`, `c\|d`, `back\slash`, `trail\`.
    let input = b"k,v
plain,1
a|b,2
c\\|d,3
back\\slash,4
trail\\,5
";
    let output = run(&["--markdown"], input);
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();

    // Re-implement the CommonMark table-row decode: a backslash escapes the
    // next character, and (in this writer's dialect) <br> is a newline.
    fn decode(row: &str) -> Vec<String> {
        let row = row.strip_prefix('|').unwrap().strip_suffix('|').unwrap();
        let mut cells = Vec::new();
        let mut cell = String::new();
        let mut characters = row.chars();