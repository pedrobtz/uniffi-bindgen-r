/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

use std::process::ExitCode;

use anyhow::{bail, Context, Result};
use camino::Utf8PathBuf;

const USAGE: &str = "\
Usage: uniffi-bindgen-r [--out-dir DIR] [--crate NAME] LIBRARY

Write R bindings for the UniFFI crates in LIBRARY, a built cdylib, one file
per crate named <crate>.R. They run on the zuffi R package:
zuffi::uniffi_load(LIBRARY) finds the file beside the library.

Options:
  -o, --out-dir DIR   where to write the files (default: LIBRARY's directory)
  -c, --crate NAME    only the crate NAME
  -V, --version       print the version, with the UniFFI version it targets
  -h, --help          print this help
";

struct Args {
    library: Utf8PathBuf,
    out_dir: Option<Utf8PathBuf>,
    crate_name: Option<String>,
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Option<Args>> {
    let mut library = None;
    let mut out_dir = None;
    let mut crate_name = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(None);
            }
            "-V" | "--version" => {
                println!("uniffi-bindgen-r {}", uniffi_bindgen_r::VERSION);
                return Ok(None);
            }
            "-o" | "--out-dir" => {
                out_dir = Some(Utf8PathBuf::from(
                    args.next().context("--out-dir needs a directory")?,
                ));
            }
            "-c" | "--crate" => {
                crate_name = Some(args.next().context("--crate needs a crate name")?);
            }
            s if s.starts_with('-') && s.len() > 1 => bail!("unknown option {s}\n\n{USAGE}"),
            _ => {
                if library.is_some() {
                    bail!("give one library\n\n{USAGE}");
                }
                library = Some(Utf8PathBuf::from(arg));
            }
        }
    }
    let Some(library) = library else {
        bail!("give the library to read\n\n{USAGE}");
    };
    Ok(Some(Args {
        library,
        out_dir,
        crate_name,
    }))
}

fn run() -> Result<()> {
    let Some(args) = parse_args(std::env::args().skip(1))? else {
        return Ok(());
    };
    let out_dir = match args.out_dir {
        Some(dir) => dir,
        None => match args.library.parent() {
            Some(p) if !p.as_str().is_empty() => p.to_path_buf(),
            _ => Utf8PathBuf::from("."),
        },
    };
    let bindings = uniffi_bindgen_r::generate(&args.library, args.crate_name.as_deref())?;
    std::fs::create_dir_all(&out_dir).with_context(|| format!("creating {out_dir}"))?;
    for b in bindings {
        for s in &b.skipped {
            eprintln!("uniffi-bindgen-r: {}: not bound: {s}", b.crate_name);
        }
        let path = out_dir.join(&b.file_name);
        std::fs::write(&path, b.source).with_context(|| format!("writing {path}"))?;
        println!("{path}");
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("uniffi-bindgen-r: {e:#}");
            ExitCode::FAILURE
        }
    }
}
