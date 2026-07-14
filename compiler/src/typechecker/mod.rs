//! Type checker for KIRU-LANG

use crate::error::Result;
use crate::parser::Program;

/// Type-checked AST (for now, same as regular AST)
pub type TypedProgram = Program;

/// Type check a program
pub fn check(program: Program) -> Result<TypedProgram> {
    // TODO: Implement type checker
    // For now, just return the program unchanged
    Ok(program)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_type_check_empty() {
        let program = Program {
            module: None,
            imports: vec![],
            definitions: vec![],
            exports: vec![],
        };
        
        let result = check(program);
        assert!(result.is_ok());
    }
}
