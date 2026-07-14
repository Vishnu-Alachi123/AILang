//! KIRU-LANG Compiler Library
//!
//! This library provides the core compiler functionality for KIRU-LANG,
//! an AI-optimized programming language.

pub mod lexer;
pub mod parser;
pub mod typechecker;
pub mod effectchecker;
pub mod codegen;
pub mod interpreter;
pub mod error;
pub mod utils;

pub use error::{CompilerError, Result};
pub use interpreter::{Interpreter, Value};

/// Compiler version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Compile a KIRU-LANG source file to LLVM IR
pub fn compile_to_ir(source: &str, filename: &str) -> Result<String> {
    // Lex
    let tokens = lexer::lex(source, filename)?;
    
    // Parse
    let ast = parser::parse(tokens, filename)?;
    
    // Type check
    let typed_ast = typechecker::check(ast)?;
    
    // Effect check
    let verified_ast = effectchecker::check(typed_ast)?;
    
    // Generate LLVM IR
    let ir = codegen::generate(verified_ast)?;
    
    Ok(ir)
}

/// Parse, check, and run a KIRU-LANG source file with the tree-walking
/// interpreter. Executes the given entry function (default `main`) and returns
/// its value. Requires no LLVM install.
pub fn run_source(source: &str, filename: &str, entry: &str, args: Vec<Value>) -> Result<Value> {
    let tokens = lexer::lex(source, filename)?;
    let ast = parser::parse(tokens, filename)?;
    let typed_ast = typechecker::check(ast)?;
    let verified_ast = effectchecker::check(typed_ast)?;
    let interp = Interpreter::new(&verified_ast);
    interp.run(entry, args)
}

/// Compile a KIRU-LANG source file to native executable
pub fn compile_to_executable(
    source: &str,
    filename: &str,
    output_path: &str,
    optimize: bool,
) -> Result<()> {
    // Lex
    let tokens = lexer::lex(source, filename)?;
    
    // Parse
    let ast = parser::parse(tokens, filename)?;
    
    // Type check
    let typed_ast = typechecker::check(ast)?;
    
    // Effect check
    let verified_ast = effectchecker::check(typed_ast)?;
    
    // Generate and compile
    codegen::compile_to_executable(verified_ast, output_path, optimize)?;
    
    Ok(())
}
