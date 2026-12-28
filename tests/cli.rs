use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};

use krabpdf::MAX_HTML_BYTES;

#[test]
fn renders_static_html_above_the_default_limit_from_file_and_stdin() {
    let directory = tempfile::tempdir().unwrap();
    let options = directory.path().join("options.json");
    let input = directory.path().join("large.html");
    let output = directory.path().join("large.pdf");
    let padding = "x".repeat(MAX_HTML_BYTES);
    let html = format!("<!doctype html><!--{padding}--><h1>End of document</h1>");
    fs::write(&input, &html).unwrap();
    fs::write(
        &options,
        format!(r#"{{"javaScript":false,"maxHtmlBytes":{}}}"#, html.len()),
    )
    .unwrap();

    let result = Command::new(env!("CARGO_BIN_EXE_krabpdf"))
        .arg("render")
        .arg(&input)
        .arg(&output)
        .arg(&options)
        .output()
        .unwrap();
    assert!(result.status.success(), "{:?}", result.stderr);
    assert_pdf_has_ending(&fs::read(output).unwrap());

    let mut child = Command::new(env!("CARGO_BIN_EXE_krabpdf"))
        .args(["render", "-", "-"])
        .arg(&options)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(html.as_bytes())
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success(), "{:?}", result.stderr);
    assert_pdf_has_ending(&result.stdout);
}

#[test]
fn rejects_oversized_input_before_decoding_a_split_utf8_character() {
    let directory = tempfile::tempdir().unwrap();
    let options = directory.path().join("options.json");
    let input = directory.path().join("large.html");
    let output = directory.path().join("large.pdf");
    fs::write(&input, "aé").unwrap();
    fs::write(&options, r#"{"javaScript":false,"maxHtmlBytes":1}"#).unwrap();

    let result = Command::new(env!("CARGO_BIN_EXE_krabpdf"))
        .arg("render")
        .arg(&input)
        .arg(&output)
        .arg(&options)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("HTML exceeds the input size limit"));
    assert!(!output.exists());
}

fn assert_pdf_has_ending(bytes: &[u8]) {
    let pdf = lopdf::Document::load_mem(bytes).unwrap();
    assert!(pdf.extract_text(&[1]).unwrap().contains("End of document"));
}
