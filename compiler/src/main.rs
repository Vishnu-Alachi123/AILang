//! KIRU-LANG Compiler CLI

use clap::{Parser, Subcommand};
use kiru_compiler::{compile_to_executable, compile_to_ir, error::format_error, run_source, Value};
use std::fs;
use std::path::PathBuf;
use std::process;

#[derive(Parser)]
#[command(name = "kiruc")]
#[command(about = "KIRU-LANG Compiler", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compile a .kiru file to an executable
    Build {
        /// Input .kiru file
        #[arg(value_name = "FILE")]
        input: PathBuf,
        
        /// Output executable path
        #[arg(short, long, value_name = "FILE")]
        output: Option<PathBuf>,
        
        /// Enable optimizations
        #[arg(short = 'O', long)]
        optimize: bool,
    },
    
    /// Compile a .kiru file to LLVM IR
    Ir {
        /// Input .kiru file
        #[arg(value_name = "FILE")]
        input: PathBuf,
        
        /// Output .ll file
        #[arg(short, long, value_name = "FILE")]
        output: Option<PathBuf>,
    },
    
    /// Check a .kiru file for errors without compiling
    Check {
        /// Input .kiru file
        #[arg(value_name = "FILE")]
        input: PathBuf,
    },

    /// Run a .kiru file with the built-in interpreter (no LLVM required)
    Run {
        /// Input .kiru file
        #[arg(value_name = "FILE")]
        input: PathBuf,

        /// Entry function to execute
        #[arg(short, long, default_value = "main")]
        entry: String,

        /// Integer arguments to pass to the entry function
        #[arg(short, long, value_name = "INT", num_args = 0..)]
        args: Vec<i64>,
    },

    /// Show version information
    Version,
}

fn main() {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Build { input, output, optimize } => {
            if let Err(e) = build_command(input, output, optimize) {
                eprintln!("{}", e);
                process::exit(1);
            }
        }
        Commands::Ir { input, output } => {
            if let Err(e) = ir_command(input, output) {
                eprintln!("{}", e);
                process::exit(1);
            }
        }
        Commands::Check { input } => {
            if let Err(e) = check_command(input) {
                eprintln!("{}", e);
                process::exit(1);
            }
        }
        Commands::Run { input, entry, args } => {
            if let Err(e) = run_command(input, entry, args) {
                eprintln!("{}", e);
                process::exit(1);
            }
        }
        Commands::Version => {
            println!("kiruc {}", kiru_compiler::VERSION);
            println!("KIRU-LANG Compiler");
        }
    }
}

fn build_command(input: PathBuf, output: Option<PathBuf>, optimize: bool) -> Result<(), String> {
    // Read source file
    let source = fs::read_to_string(&input)
        .map_err(|e| format!("Failed to read file '{}': {}", input.display(), e))?;
    
    let filename = input.to_str().unwrap_or("unknown");
    
    // Determine output path
    let output_path = output.unwrap_or_else(|| {
        let mut path = input.clone();
        path.set_extension("");
        path
    });
    
    // Compile
    match compile_to_executable(&source, filename, output_path.to_str().unwrap(), optimize) {
        Ok(_) => {
            println!("Compiled successfully: {}", output_path.display());
            Ok(())
        }
        Err(e) => {
            let formatted = format_error(&e, &source, filename);
            Err(formatted)
        }
    }
}

fn ir_command(input: PathBuf, output: Option<PathBuf>) -> Result<(), String> {
    // Read source file
    let source = fs::read_to_string(&input)
        .map_err(|e| format!("Failed to read file '{}': {}", input.display(), e))?;
    
    let filename = input.to_str().unwrap_or("unknown");
    
    // Compile to IR
    match compile_to_ir(&source, filename) {
        Ok(ir) => {
            if let Some(output_path) = output {
                fs::write(&output_path, ir)
                    .map_err(|e| format!("Failed to write IR to '{}': {}", output_path.display(), e))?;
                println!("Generated IR: {}", output_path.display());
            } else {
                println!("{}", ir);
            }
            Ok(())
        }
        Err(e) => {
            let formatted = format_error(&e, &source, filename);
            Err(formatted)
        }
    }
}

fn run_command(input: PathBuf, entry: String, args: Vec<i64>) -> Result<(), String> {
    let source = fs::read_to_string(&input)
        .map_err(|e| format!("Failed to read file '{}': {}", input.display(), e))?;
    let filename = input.to_str().unwrap_or("unknown");

    let arg_vals: Vec<Value> = args.into_iter().map(Value::Int).collect();

    match run_source(&source, filename, &entry, arg_vals) {
        Ok(value) => {
            println!("{}", value);
            Ok(())
        }
        Err(e) => Err(format_error(&e, &source, filename)),
    }
}

fn check_command(input: PathBuf) -> Result<(), String> {
    // Read source file
    let source = fs::read_to_string(&input)
        .map_err(|e| format!("Failed to read file '{}': {}", input.display(), e))?;
    
    let filename = input.to_str().unwrap_or("unknown");
    
    // Compile to IR (which does all checks)
    match compile_to_ir(&source, filename) {
        Ok(_) => {
            println!("✓ No errors found in {}", input.display());
            Ok(())
        }
        Err(e) => {
            let formatted = format_error(&e, &source, filename);
            Err(formatted)
        }
    }
}
