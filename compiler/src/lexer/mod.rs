//! Lexer for KIRU-LANG
//!
//! Converts source code into a stream of tokens.

pub mod token;

use crate::error::{CompilerError, Result, Span};
use logos::Logos;
pub use token::{Token, TokenKind};

/// Lex source code into tokens
pub fn lex(source: &str, filename: &str) -> Result<Vec<Token>> {
    let mut lexer = TokenKind::lexer(source);
    let mut tokens = Vec::new();
    let mut line = 1;
    let mut column = 1;
    let mut byte_pos = 0;
    
    while let Some(token_result) = lexer.next() {
        let span_range = lexer.span();
        let lexeme = lexer.slice().to_string();
        
        // Calculate line and column
        let start_byte = span_range.start;
        let end_byte = span_range.end;
        
        // Update line and column based on characters between last token and this one
        for ch in source[byte_pos..start_byte].chars() {
            if ch == '\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
        }
        
        let token_line = line;
        let token_column = column;
        
        // Update position for the current token
        for ch in lexeme.chars() {
            if ch == '\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
        }
        
        byte_pos = end_byte;
        
        let span = Span::new(start_byte, end_byte, token_line, token_column);
        
        match token_result {
            Ok(kind) => {
                // Skip error tokens
                if kind != TokenKind::Error {
                    tokens.push(Token::new(kind, span, lexeme));
                }
            }
            Err(_) => {
                return Err(CompilerError::lexer_error(
                    format!("Unexpected character: '{}'", lexeme),
                    span,
                ));
            }
        }
    }
    
    // Add EOF token
    let eof_span = Span::new(source.len(), source.len(), line, column);
    tokens.push(Token::new(TokenKind::Eof, eof_span, String::new()));
    
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_lex_keywords() {
        let source = "DEF INPUT OUTPUT SIDE_EFFECTS STEPS RETURN";
        let tokens = lex(source, "test.kiru").unwrap();
        
        assert_eq!(tokens.len(), 7); // 6 keywords + EOF
        assert_eq!(tokens[0].kind, TokenKind::Def);
        assert_eq!(tokens[1].kind, TokenKind::Input);
        assert_eq!(tokens[2].kind, TokenKind::Output);
        assert_eq!(tokens[3].kind, TokenKind::SideEffects);
        assert_eq!(tokens[4].kind, TokenKind::Steps);
        assert_eq!(tokens[5].kind, TokenKind::Return);
        assert_eq!(tokens[6].kind, TokenKind::Eof);
    }
    
    #[test]
    fn test_lex_identifiers() {
        let source = "foo bar_baz hello123 _private";
        let tokens = lex(source, "test.kiru").unwrap();
        
        assert_eq!(tokens.len(), 5); // 4 identifiers + EOF
        assert_eq!(tokens[0].kind, TokenKind::Identifier);
        assert_eq!(tokens[0].lexeme, "foo");
        assert_eq!(tokens[1].kind, TokenKind::Identifier);
        assert_eq!(tokens[1].lexeme, "bar_baz");
    }
    
    #[test]
    fn test_lex_integers() {
        let source = "42 -100 0 999";
        let tokens = lex(source, "test.kiru").unwrap();
        
        assert_eq!(tokens.len(), 5); // 4 integers + EOF
        assert_eq!(tokens[0].kind, TokenKind::IntLiteral);
        assert_eq!(tokens[0].lexeme, "42");
        assert_eq!(tokens[1].kind, TokenKind::IntLiteral);
        assert_eq!(tokens[1].lexeme, "-100");
    }
    
    #[test]
    fn test_lex_floats() {
        let source = "3.14 -2.5 1.0e10 2.5e-3";
        let tokens = lex(source, "test.kiru").unwrap();
        
        assert_eq!(tokens.len(), 5); // 4 floats + EOF
        assert_eq!(tokens[0].kind, TokenKind::FloatLiteral);
        assert_eq!(tokens[0].lexeme, "3.14");
        assert_eq!(tokens[1].kind, TokenKind::FloatLiteral);
        assert_eq!(tokens[1].lexeme, "-2.5");
    }
    
    #[test]
    fn test_lex_strings() {
        let source = r#""hello" "world\n" "escaped\"quote""#;
        let tokens = lex(source, "test.kiru").unwrap();
        
        assert_eq!(tokens.len(), 4); // 3 strings + EOF
        assert_eq!(tokens[0].kind, TokenKind::StringLiteral);
        assert_eq!(tokens[0].lexeme, r#""hello""#);
    }
    
    #[test]
    fn test_lex_chars() {
        let source = r"'a' 'b' '\n' '\t'";
        let tokens = lex(source, "test.kiru").unwrap();
        
        assert_eq!(tokens.len(), 5); // 4 chars + EOF
        assert_eq!(tokens[0].kind, TokenKind::CharLiteral);
        assert_eq!(tokens[0].lexeme, "'a'");
    }
    
    #[test]
    fn test_lex_operators() {
        let source = "ADD SUB MUL DIV MOD POW NEG";
        let tokens = lex(source, "test.kiru").unwrap();
        
        assert_eq!(tokens.len(), 8); // 7 operators + EOF
        assert_eq!(tokens[0].kind, TokenKind::Add);
        assert_eq!(tokens[1].kind, TokenKind::Sub);
        assert_eq!(tokens[2].kind, TokenKind::Mul);
    }
    
    #[test]
    fn test_lex_delimiters() {
        let source = "( ) [ ] { } , : . = ->";
        let tokens = lex(source, "test.kiru").unwrap();
        
        assert_eq!(tokens.len(), 12); // 11 delimiters + EOF
        assert_eq!(tokens[0].kind, TokenKind::LeftParen);
        assert_eq!(tokens[1].kind, TokenKind::RightParen);
        assert_eq!(tokens[2].kind, TokenKind::LeftBracket);
    }
    
    #[test]
    fn test_lex_comments() {
        let source = r#"
            // This is a comment
            DEF foo
            /* Multi-line
               comment */
            RETURN
        "#;
        let tokens = lex(source, "test.kiru").unwrap();
        
        // Comments should be skipped
        assert_eq!(tokens.len(), 4); // DEF, foo, RETURN, EOF
        assert_eq!(tokens[0].kind, TokenKind::Def);
        assert_eq!(tokens[1].kind, TokenKind::Identifier);
        assert_eq!(tokens[2].kind, TokenKind::Return);
    }
    
    #[test]
    fn test_lex_function_definition() {
        let source = r#"
            DEF add {
              INPUT: (a:INT, b:INT)
              OUTPUT: INT
              SIDE_EFFECTS: []
              STEPS: [
                RETURN ADD(a, b)
              ]
            }
        "#;
        let tokens = lex(source, "test.kiru").unwrap();
        
        // Should successfully lex all tokens
        assert!(tokens.len() > 20);
        assert_eq!(tokens[0].kind, TokenKind::Def);
    }
    
    #[test]
    fn test_lex_line_numbers() {
        let source = "DEF\nINPUT\nOUTPUT";
        let tokens = lex(source, "test.kiru").unwrap();
        
        assert_eq!(tokens[0].span.line, 1);
        assert_eq!(tokens[1].span.line, 2);
        assert_eq!(tokens[2].span.line, 3);
    }
    
    #[test]
    fn test_lex_column_numbers() {
        let source = "DEF INPUT OUTPUT";
        let tokens = lex(source, "test.kiru").unwrap();
        
        assert_eq!(tokens[0].span.column, 1);
        assert_eq!(tokens[1].span.column, 5);
        assert_eq!(tokens[2].span.column, 11);
    }
}
