use pewter::compile::{compile, compile_to_object};
use pewter::ld::compile_to_executable;
use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::Path;
use std::process;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutputFormat {
    LlvmIr,
    Object,
    Executable,
}

fn usage() -> ! {
    eprintln!("Usage: pewter [options] [file]");
    eprintln!();
    eprintln!("Options:");
    eprintln!("  -o <file>     Write output to <file>");
    eprintln!("  --emit-ir     Emit LLVM IR (default)");
    eprintln!("  --emit-obj    Emit object file");
    eprintln!("  --emit-exe    Emit executable");
    eprintln!();
    eprintln!("If no file is given, read from stdin.");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let mut input_path: Option<String> = None;
    let mut output_path: Option<String> = None;
    let mut output_format: OutputFormat = OutputFormat::LlvmIr;

    let mut i = 1;
    for arg in &args {
        match arg.as_str() {
            "-o" => {
                i += 1;
                if i >= args.len() {
                    usage();
                }
                output_path = Some(args[i].clone());
            }
            "--emit-ir" => output_format = OutputFormat::LlvmIr,
            "--emit-obj" => output_format = OutputFormat::Object,
            "--emit-exe" => output_format = OutputFormat::Executable,
            "-h" | "--help" => usage(),
            s if s.starts_with('-') => {
                eprintln!("pewter: unknown option '{}'", s);
                process::exit(1);
            }
            _ => {
                if input_path.is_some() {
                    usage();
                }
                input_path = Some(args[i].clone());
            }
        }
    }

    let source = match input_path {
        Some(ref path) => fs::read_to_string(path).unwrap_or_else(|e| {
            eprintln!("pewter: failed to read '{}': {}", path, e);
            process::exit(1);
        }),
        None => {
            let mut s = String::new();
            io::stdin().read_to_string(&mut s).unwrap_or_else(|e| {
                eprintln!("pewter: failed to read stdin: {}", e);
                process::exit(1);
            });
            s
        }
    };

    match output_format {
        OutputFormat::LlvmIr => match compile(&source) {
            Ok(ir) => {
                if let Some(ref path) = output_path {
                    fs::write(path, &ir).unwrap_or_else(|e| {
                        eprintln!("pewter: failed to write '{}': {}", path, e);
                        process::exit(1);
                    });
                } else {
                    print!("{}", ir);
                }
            }
            Err(e) => {
                eprintln!("Compile error: {}", e);
                process::exit(1);
            }
        },
        OutputFormat::Object => {
            let path = output_path.unwrap_or_else(|| {
                let base = input_path
                    .as_ref()
                    .and_then(|p| Path::new(p).file_stem()?.to_str())
                    .unwrap_or("a");
                format!("{}.o", base)
            });
            match compile_to_object(&source, &path) {
                Ok(()) => {}
                Err(e) => {
                    eprintln!("Compile error: {}", e);
                    process::exit(1);
                }
            }
        }
        OutputFormat::Executable => {
            let path = output_path.unwrap_or_else(|| {
                let base = input_path
                    .as_ref()
                    .and_then(|p| Path::new(p).file_stem()?.to_str())
                    .unwrap_or("a.out");
                base.to_string()
            });
            match compile_to_executable(&source, &path) {
                Ok(()) => {}
                Err(e) => {
                    eprintln!("Compile error: {}", e);
                    process::exit(1);
                }
            }
        }
    }
}
