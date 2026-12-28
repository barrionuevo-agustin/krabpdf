use std::{
    env, fs,
    io::{self, Read},
    path::Path,
    process::{Command, ExitCode, Stdio},
};

use krabpdf::{RenderError, RenderOptions, render};

const USAGE: &str = "Usage: krabpdf render <input.html|-> <output.pdf|-> [options.json]";

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [help] if help == "--help" || help == "-h" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        [command, input, output, options @ ..] if command == "render" && options.len() <= 1 => {
            let input = Path::new(input);
            let output = Path::new(output);
            let options = options.first().map(Path::new);
            let result = if output == Path::new("-") {
                convert_to_stdout(input, options)
            } else {
                convert(input, output, options)
            };
            match result {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("krabpdf: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn convert_to_stdout(
    input: &Path,
    options: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    // The layout backend prints recoverable HTML parse messages to stdout. Isolate that stream
    // so callers who request a binary PDF can pipe it without those messages mixed into it.
    let temp = tempfile::tempdir()?;
    let output = temp.path().join("output.pdf");
    let mut command = Command::new(env::current_exe()?);
    command
        .arg("render")
        .arg(input)
        .arg(&output)
        .stdout(Stdio::null());
    if let Some(options) = options {
        command.arg(options);
    }
    if !command.status()?.success() {
        return Err(io::Error::other("could not render PDF to stdout").into());
    }
    io::copy(&mut fs::File::open(output)?, &mut io::stdout().lock())?;
    Ok(())
}

fn convert(
    input: &Path,
    output: &Path,
    options: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    let options: RenderOptions = match options {
        Some(path) => serde_json::from_slice(&fs::read(path)?)?,
        None => RenderOptions::default(),
    };
    let input_limit = options.html_byte_limit()?;
    let read_limit = (input_limit + 1) as u64;
    let mut html = Vec::new();
    if input == Path::new("-") {
        io::stdin().lock().take(read_limit).read_to_end(&mut html)?;
    } else {
        fs::File::open(input)?
            .take(read_limit)
            .read_to_end(&mut html)?;
    }
    if html.len() > input_limit {
        return Err(RenderError::Limit("HTML exceeds the input size limit").into());
    }
    let pdf = render(std::str::from_utf8(&html)?, &options)?;
    fs::write(output, pdf)?;
    Ok(())
}
