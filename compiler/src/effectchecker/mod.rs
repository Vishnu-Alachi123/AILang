//! Effect checker for KIRU-LANG

use crate::error::Result;
use crate::typechecker::TypedProgram;

/// Effect-verified AST (for now, same as typed AST)
pub type VerifiedProgram = TypedProgram;

/// Check side effects in a program
pub fn check(program: TypedProgram) -> Result<VerifiedProgram> {
    // TODO: Implement effect checker
    // For now, just return the program unchanged
    Ok(program)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Program;
    
    #[test]
    fn test_effect_check_empty() {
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
