//! KIRU-LANG Compiler Library
//!
//! This library provides the core compiler functionality for KIRU-LANG,
//! an AI-optimized programming language.

pub mod lexer;
pub mod parser;
pub mod typechecker;
pub mod effectchecker;
pub mod codegen;
pub mod error;
pub mod utils;

pub use error::{CompilerError, Result};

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
