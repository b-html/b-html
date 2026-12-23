use std::ffi::OsStr;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;

/// A CLI for b-html (b-html to HTML converter)
#[derive(clap::Parser)]
#[command(version)]
struct Cli {
    /// A b-html file (*.bhtml) or a directory containing b-html files
    file: PathBuf,
    /// The compile mode
    #[arg(short, long, value_enum, default_value_t = Mode::B2h)]
    mode: Mode,
    /// The output directory for compiled HTML
    #[arg(short, long, value_name = "DIR")]
    output: Option<PathBuf>,
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum Mode {
    /// b-html to HTML
    B2h,
    /// HTML to b-html (not supported yet)
    H2b,
}

fn main() -> ExitCode {
    let cli = <Cli as clap::Parser>::parse();
    match run(cli) {
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
        Ok(()) => ExitCode::SUCCESS,
    }
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.mode {
        Mode::B2h => {
            // do nothing
        }
        Mode::H2b => return Err("h2b mode is not supported yet".to_owned()),
    }

    if is_dir(&cli.file)? {
        // Without `--output`, the HTML files are written next to the b-html files.
        let dir = cli.output.unwrap_or_else(|| cli.file.clone());
        for path in read_dir_sorted(&cli.file)? {
            compile_recursive(&path, &dir)?;
        }
        Ok(())
    } else {
        compile(&cli.file, cli.output.as_deref())
    }
}

fn compile_recursive(src: &Path, dir: &Path) -> Result<(), String> {
    if is_dir(src)? {
        let dir = match src.file_name() {
            None => dir.to_path_buf(),
            Some(name) => dir.join(name),
        };
        for path in read_dir_sorted(src)? {
            compile_recursive(&path, &dir)?;
        }
        Ok(())
    } else {
        compile(src, Some(dir))
    }
}

/// Compiles `src` (`*.bhtml`) into `dir` (or the directory of `src`).
///
/// Files with other extensions are ignored.
fn compile(src: &Path, dir: Option<&Path>) -> Result<(), String> {
    if src.extension() != Some(OsStr::new("bhtml")) {
        return Ok(());
    }

    let source = std::fs::read_to_string(src).map_err(|e| io_error(src, e))?;
    let html = b_html::convert(&source).map_err(|e| {
        let path = std::path::absolute(src).unwrap_or_else(|_| src.to_path_buf());
        format!(
            "{}:{}:{}: error: {}",
            path.display(),
            e.line_number(),
            e.column_number(),
            e
        )
    })?;

    let dir = match dir {
        None => src.parent().unwrap_or(Path::new("")),
        Some(dir) => dir,
    };
    let mut file_name = src.file_stem().unwrap_or_default().to_os_string();
    file_name.push(".html");
    let dst = dir.join(file_name);
    std::fs::create_dir_all(dir).map_err(|e| io_error(dir, e))?;
    std::fs::write(&dst, html).map_err(|e| io_error(&dst, e))?;
    Ok(())
}

fn is_dir(path: &Path) -> Result<bool, String> {
    std::fs::metadata(path)
        .map(|metadata| metadata.is_dir())
        .map_err(|e| io_error(path, e))
}

fn read_dir_sorted(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut paths = std::fs::read_dir(dir)
        .and_then(|entries| {
            entries
                .map(|entry| entry.map(|entry| entry.path()))
                .collect::<Result<Vec<PathBuf>, std::io::Error>>()
        })
        .map_err(|e| io_error(dir, e))?;
    paths.sort();
    Ok(paths)
}

fn io_error(path: &Path, e: std::io::Error) -> String {
    format!("{}: {}", path.display(), e)
}
