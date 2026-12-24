use std::path::Path;
use std::process::Command;
use std::process::Output;

use anyhow::Context as _;

fn b_html(current_dir: &Path, args: &[&str]) -> anyhow::Result<Output> {
    Ok(Command::new(env!("CARGO_BIN_EXE_b-html"))
        .current_dir(current_dir)
        .args(args)
        .output()?)
}

fn write(path: &Path, contents: &str) -> anyhow::Result<()> {
    let dir = path.parent().context("no parent directory")?;
    std::fs::create_dir_all(dir)?;
    std::fs::write(path, contents)?;
    Ok(())
}

fn read(path: &Path) -> anyhow::Result<String> {
    Ok(std::fs::read_to_string(path)?)
}

#[test]
fn test_file() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    write(&temp.path().join("index.bhtml"), "<p\n  hello\n")?;

    let output = b_html(temp.path(), &["index.bhtml"])?;

    assert!(output.status.success());
    assert_eq!(read(&temp.path().join("index.html"))?, "<p>hello</p>");
    Ok(())
}

#[test]
fn test_file_with_output() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    write(&temp.path().join("src/index.bhtml"), "<p\n")?;

    let output = b_html(temp.path(), &["-o", "public/", "src/index.bhtml"])?;

    assert!(output.status.success());
    assert_eq!(read(&temp.path().join("public/index.html"))?, "<p></p>");
    Ok(())
}

#[test]
fn test_file_with_other_extension_is_ignored() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    write(&temp.path().join("index.txt"), "<p\n")?;

    let output = b_html(temp.path(), &["index.txt"])?;

    assert!(output.status.success());
    assert!(!temp.path().join("index.html").exists());
    Ok(())
}

#[test]
fn test_dir() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    write(&temp.path().join("src/index.bhtml"), "<p\n")?;
    write(&temp.path().join("src/a/b/c.bhtml"), "<a\n")?;
    write(&temp.path().join("src/a/d.txt"), "<d\n")?;

    let output = b_html(temp.path(), &["src"])?;

    assert!(output.status.success());
    assert_eq!(read(&temp.path().join("src/index.html"))?, "<p></p>");
    assert_eq!(read(&temp.path().join("src/a/b/c.html"))?, "<a></a>");
    assert!(!temp.path().join("src/a/d.html").exists());
    Ok(())
}

#[test]
fn test_dir_with_output() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    write(&temp.path().join("src/index.bhtml"), "<p\n")?;
    write(&temp.path().join("src/a/b/c.bhtml"), "<a\n")?;

    // the usage in bouzuya/bouzuya.net
    let output = b_html(temp.path(), &["-o", "./public/", "./src/"])?;

    assert!(output.status.success());
    assert_eq!(read(&temp.path().join("public/index.html"))?, "<p></p>");
    assert_eq!(read(&temp.path().join("public/a/b/c.html"))?, "<a></a>");
    assert!(!temp.path().join("public/src").exists());
    Ok(())
}

#[test]
fn test_error() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    write(&temp.path().join("index.bhtml"), "<p\n    <p\n")?;

    let output = b_html(temp.path(), &["index.bhtml"])?;

    assert!(!output.status.success());
    let path = std::path::absolute(temp.path().join("index.bhtml"))?;
    assert_eq!(
        String::from_utf8(output.stderr)?,
        format!("{}:2:5: error: too deep indentation\n", path.display())
    );
    assert!(!temp.path().join("index.html").exists());
    Ok(())
}

#[test]
fn test_not_found() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;

    let output = b_html(temp.path(), &["not-found.bhtml"])?;

    assert!(!output.status.success());
    Ok(())
}

#[test]
fn test_mode() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    write(&temp.path().join("index.bhtml"), "<p\n")?;

    let output = b_html(temp.path(), &["-m", "b2h", "index.bhtml"])?;
    assert!(output.status.success());
    assert_eq!(read(&temp.path().join("index.html"))?, "<p></p>");

    let output = b_html(temp.path(), &["-m", "h2b", "index.html"])?;
    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8(output.stderr)?,
        "h2b mode is not supported yet\n"
    );
    Ok(())
}
