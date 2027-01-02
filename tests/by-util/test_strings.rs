macro_rules! new_ucmd {
    () => {{
        let ts = ::uutests::util::TestScenario::new(::uutests::util_name!());
        ts.cmd(env!("CARGO_BIN_EXE_strings-rs"))
    }};
}

#[test]
fn minimum_string_length() {
    let input = b"\0hello\0abc\0world!\0";

    new_ucmd!()
        .pipe_in(input.to_vec())
        .succeeds()
        .stdout_only_bytes(b"hello\nworld!\n");
    new_ucmd!()
        .args(&["-n", "3"])
        .pipe_in(input.to_vec())
        .succeeds()
        .stdout_only_bytes(b"hello\nabc\nworld!\n");
    new_ucmd!()
        .args(&["--bytes=3"])
        .pipe_in(input.to_vec())
        .succeeds()
        .stdout_only_bytes(b"hello\nabc\nworld!\n");
}

#[test]
fn offsets_and_radices() {
    let input = b"\0\0\0\0\0\0\0\0\0\0abcd\0efgh\0";

    new_ucmd!()
        .args(&["-t", "d"])
        .pipe_in(input.to_vec())
        .succeeds()
        .stdout_only_bytes(b"     10 abcd\n     15 efgh\n");
    new_ucmd!()
        .args(&["-t", "o"])
        .pipe_in(input.to_vec())
        .succeeds()
        .stdout_only_bytes(b"     12 abcd\n     17 efgh\n");
    new_ucmd!()
        .args(&["-t", "x"])
        .pipe_in(input.to_vec())
        .succeeds()
        .stdout_only_bytes(b"      a abcd\n      f efgh\n");
    new_ucmd!()
        .args(&["-o"])
        .pipe_in(input.to_vec())
        .succeeds()
        .stdout_only_bytes(b"     12 abcd\n     17 efgh\n");
}

#[test]
fn file_name_and_separator() {
    let input = b"\0hello\0world\0";

    new_ucmd!()
        .args(&["-f"])
        .pipe_in(input.to_vec())
        .succeeds()
        .stdout_only_bytes(b"{standard input}: hello\n{standard input}: world\n");
    new_ucmd!()
        .args(&["-s", "|"])
        .pipe_in(input.to_vec())
        .succeeds()
        .stdout_only_bytes(b"hello|world|");
    new_ucmd!()
        .args(&["-f", "-s", "|"])
        .pipe_in(input.to_vec())
        .succeeds()
        .stdout_only_bytes(b"{standard input}: hello|{standard input}: world|");
}

#[test]
fn whitespace() {
    let input = b"\0aaaa\tbbbb\0cccc\ndddd\0eeee\x0bffff\0";

    // Tab is always allowed; other whitespace splits strings by default.
    new_ucmd!()
        .pipe_in(input.to_vec())
        .succeeds()
        .stdout_only_bytes(b"aaaa\tbbbb\ncccc\ndddd\neeee\nffff\n");

    // With -w, all whitespace stays inside the string.
    new_ucmd!()
        .args(&["-w", "-s", "|"])
        .pipe_in(input.to_vec())
        .succeeds()
        .stdout_only_bytes(b"aaaa\tbbbb|cccc\ndddd|eeee\x0bffff|");
}

#[test]
fn encodings() {
    new_ucmd!()
        .pipe_in(b"\0hello\x80world\0".to_vec())
        .succeeds()
        .stdout_only_bytes(b"hello\nworld\n");
    new_ucmd!()
        .args(&["-e", "S"])
        .pipe_in(b"\0hello\x80world\0".to_vec())
        .succeeds()
        .stdout_only_bytes(b"hello\x80world\n");

    let utf16le = b"h\0e\0l\0l\0o\0\0\0w\0o\0r\0l\0d\0";
    new_ucmd!()
        .args(&["-e", "l"])
        .pipe_in(utf16le.to_vec())
        .succeeds()
        .stdout_only_bytes(b"hello\nworld\n");
}

#[test]
fn long_string_across_read_boundary() {
    let long = "x".repeat(5000);
    let input = format!("\0{long}\0short\0").into_bytes();
    let expected = format!("{long}\nshort\n");

    new_ucmd!()
        .pipe_in(input)
        .succeeds()
        .stdout_only_bytes(expected.as_bytes());
}

#[test]
fn version_aliases() {
    for flag in ["-v", "-V", "--version"] {
        new_ucmd!()
            .arg(flag)
            .succeeds()
            .stdout_contains("strings-rs");
    }
}

#[test]
fn file_input() {
    new_ucmd!()
        .args(&["-f", "sample.bin"])
        .succeeds()
        .stdout_only("sample.bin: alpha\nsample.bin: beta\n");
}

#[test]
fn missing_file_and_invalid_minimum() {
    new_ucmd!()
        .arg("missing.bin")
        .fails()
        .code_is(1)
        .stdout_is_bytes(b"")
        .stderr_contains("strings: 'missing.bin': ");

    new_ucmd!()
        .args(&["-n", "0"])
        .fails()
        .code_is(1)
        .stdout_is_bytes(b"")
        .stderr_is("strings: minimum string length is too small: 0\n");
}
