use std::path::Path;
use std::process::Command;
use std::process::Output;

fn b_html(current_dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_b-html"))
        .current_dir(current_dir)
        .args(args)
        .output()
        .unwrap()
}

fn write(path: &Path, contents: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, contents).unwrap();
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn test_file() {
    let temp = tempfile::tempdir().unwrap();
    write(&temp.path().join("index.bhtml"), "<p\n  hello\n");

    let output = b_html(temp.path(), &["index.bhtml"]);

    assert!(output.status.success());
    assert_eq!(read(&temp.path().join("index.html")), "<p>hello</p>");
}

#[test]
fn test_file_with_output() {
    let temp = tempfile::tempdir().unwrap();
    write(&temp.path().join("src/index.bhtml"), "<p\n");

    let output = b_html(temp.path(), &["-o", "public/", "src/index.bhtml"]);

    assert!(output.status.success());
    assert_eq!(read(&temp.path().join("public/index.html")), "<p></p>");
}

#[test]
fn test_file_with_other_extension_is_ignored() {
    let temp = tempfile::tempdir().unwrap();
    write(&temp.path().join("index.txt"), "<p\n");

    let output = b_html(temp.path(), &["index.txt"]);

    assert!(output.status.success());
    assert!(!temp.path().join("index.html").exists());
}

#[test]
fn test_dir() {
    let temp = tempfile::tempdir().unwrap();
    write(&temp.path().join("src/index.bhtml"), "<p\n");
    write(&temp.path().join("src/a/b/c.bhtml"), "<a\n");
    write(&temp.path().join("src/a/d.txt"), "<d\n");

    let output = b_html(temp.path(), &["src"]);

    assert!(output.status.success());
    assert_eq!(read(&temp.path().join("src/index.html")), "<p></p>");
    assert_eq!(read(&temp.path().join("src/a/b/c.html")), "<a></a>");
    assert!(!temp.path().join("src/a/d.html").exists());
}

#[test]
fn test_dir_with_output() {
    let temp = tempfile::tempdir().unwrap();
    write(&temp.path().join("src/index.bhtml"), "<p\n");
    write(&temp.path().join("src/a/b/c.bhtml"), "<a\n");

    // the usage in bouzuya/bouzuya.net
    let output = b_html(temp.path(), &["-o", "./public/", "./src/"]);

    assert!(output.status.success());
    assert_eq!(read(&temp.path().join("public/index.html")), "<p></p>");
    assert_eq!(read(&temp.path().join("public/a/b/c.html")), "<a></a>");
    assert!(!temp.path().join("public/src").exists());
}

#[test]
fn test_error() {
    let temp = tempfile::tempdir().unwrap();
    write(&temp.path().join("index.bhtml"), "<p\n    <p\n");

    let output = b_html(temp.path(), &["index.bhtml"]);

    assert!(!output.status.success());
    let path = std::path::absolute(temp.path().join("index.bhtml")).unwrap();
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        format!("{}:2:5: error: too deep indentation\n", path.display())
    );
    assert!(!temp.path().join("index.html").exists());
}

#[test]
fn test_not_found() {
    let temp = tempfile::tempdir().unwrap();

    let output = b_html(temp.path(), &["not-found.bhtml"]);

    assert!(!output.status.success());
}

#[test]
fn test_mode() {
    let temp = tempfile::tempdir().unwrap();
    write(&temp.path().join("index.bhtml"), "<p\n");

    let output = b_html(temp.path(), &["-m", "b2h", "index.bhtml"]);
    assert!(output.status.success());
    assert_eq!(read(&temp.path().join("index.html")), "<p></p>");

    let output = b_html(temp.path(), &["-m", "h2b", "index.html"]);
    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "h2b mode is not supported yet\n"
    );
}
