//! `ingot-tables`: writes the tables that Ingot is built from. `import.sh` runs it.

mod attributes;
mod def_files;
mod instructions;
mod intrinsics;
mod records;
mod views;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use clap::Parser;

use records::Records;

/// Writes the tables that Ingot is built from.
#[derive(Parser)]
struct Options {
    /// What `llvm-tblgen --dump-json` writes for Attributes.td. Without the three options about
    /// LLVM, only the files that come from Ingot's own declarations are written.
    #[arg(long)]
    attributes: Option<PathBuf>,
    /// What it writes for Intrinsics.td.
    #[arg(long)]
    intrinsics: Option<PathBuf>,
    /// The folder `llvm/include/llvm` in the sources of LLVM.
    #[arg(long)]
    include: Option<PathBuf>,
    /// The folder of Ingot.
    root: PathBuf,
}

fn main() -> ExitCode {
    match run(&Options::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ingot-tables: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(options: &Options) -> Result<(), String> {
    let core = options.root.join("crates/ingot-core/src");
    let dialect = instructions::declarations()?;
    write(&core.join("data.rs"), &instructions::data(&dialect))?;
    write(&core.join("inst.rs"), &views::views(&dialect))?;
    if let Some(path) = &options.attributes {
        write(&core.join("attr_kinds.rs"), &attributes::attributes(&records(path)?))?;
    }
    if let Some(path) = &options.intrinsics {
        let records = records(path)?;
        write(&core.join("intrinsics.txt"), &intrinsics::table(&records))?;
        write(&core.join("known.rs"), &intrinsics::names(&records))?;
    }
    if let Some(path) = &options.include {
        write(&core.join("named_numbers.rs"), &def_files::numbers(path)?)?;
    }
    Ok(())
}

fn records(path: &Path) -> Result<Records, String> {
    let text = std::fs::read_to_string(path);
    text.map_err(|error| error.to_string())
        .and_then(|text| Records::read(&text))
        .map_err(|error| format!("{}: {error}", path.display()))
}

/// Writes a file. Rust is formatted, so that it passes the same checks as the rest.
fn write(path: &Path, text: &str) -> Result<(), String> {
    let wrong = |error: String| format!("{}: {error}", path.display());
    let is_rust = path.extension().is_some_and(|end| end == "rs");
    let text = if is_rust { formatted(text).map_err(wrong)? } else { text.to_owned() };
    std::fs::write(path, text).map_err(|error| wrong(error.to_string()))
}

/// The same code as rustfmt writes it.
fn formatted(code: &str) -> Result<String, String> {
    let config = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let command = ["--edition", "2024", "--config-path", config];
    let piped = Stdio::piped;
    let started = Command::new("rustfmt").args(command).stdin(piped()).stdout(piped()).spawn();
    let mut rustfmt = started.map_err(|error| format!("rustfmt: {error}"))?;
    // rustfmt reads everything before it writes, so the pipes can't fill up.
    let mut input = rustfmt.stdin.take().expect("it has a pipe");
    input.write_all(code.as_bytes()).map_err(|error| error.to_string())?;
    drop(input);
    let done = rustfmt.wait_with_output().map_err(|error| error.to_string())?;
    if !done.status.success() {
        return Err("rustfmt refuses the code".into());
    }
    String::from_utf8(done.stdout).map_err(|error| error.to_string())
}
