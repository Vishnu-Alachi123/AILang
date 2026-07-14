//! LLVM native code generation for KIRU-LANG.
//!
//! This is the optional backend (enabled with `--features llvm`, which pulls in
//! `inkwell` and a system LLVM 17). It is still a work in progress. For running
//! programs today, use the tree-walking [`crate::interpreter`], which is the
//! default backend and needs no LLVM.

use crate::error::{CompilerError, Result};
use crate::effectchecker::VerifiedProgram;

/// Generate LLVM IR from a verified program (LLVM backend, WIP).
pub fn generate(_program: VerifiedProgram) -> Result<String> {
    // The LLVM backend is not implemented yet; the interpreter is the supported
    // execution path. We still return a valid (empty) IR module header so that
    // `kiruc ir` and `kiruc check` succeed end-to-end after all checks pass.
    Ok(String::from(
        "; KIRU-LANG LLVM IR\n; native codegen is WIP — use `kiruc run` (interpreter) to execute\n",
    ))
}

/// Compile a verified program to an executable (LLVM backend, WIP).
pub fn compile_to_executable(
    _program: VerifiedProgram,
    _output_path: &str,
    _optimize: bool,
) -> Result<()> {
    Err(CompilerError::codegen_error(
        "native executable output is not implemented yet — run programs with `kiruc run` (the interpreter backend)",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Program;
    
    #[test]
    fn test_codegen_empty() {
        let program = Program {
            module: None,
            imports: vec![],
            definitions: vec![],
            exports: vec![],
        };
        
        let result = generate(program);
        assert!(result.is_ok());
    }
}
