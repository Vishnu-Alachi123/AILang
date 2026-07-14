//! Error types for the KIRU-LANG compiler

use std::fmt;
use thiserror::Error;

/// Result type for compiler operations
pub type Result<T> = std::result::Result<T, CompilerError>;

/// Span representing a location in source code
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

impl Span {
    pub fn new(start: usize, end: usize, line: usize, column: usize) -> Self {
        Self { start, end, line, column }
    }
    
    pub fn dummy() -> Self {
        Self { start: 0, end: 0, line: 0, column: 0 }
    }
}

/// Main compiler error type
#[derive(Error, Debug)]
pub enum CompilerError {
    #[error("Lexer error at line {line}, column {column}: {message}")]
    LexerError {
        message: String,
        line: usize,
        column: usize,
        span: Span,
    },
    
    #[error("Parser error at line {line}, column {column}: {message}")]
    ParserError {
        message: String,
        line: usize,
        column: usize,
        span: Span,
    },
    
    #[error("Type error at line {line}, column {column}: {message}")]
    TypeError {
        message: String,
        line: usize,
        column: usize,
        span: Span,
    },
    
    #[error("Effect error at line {line}, column {column}: {message}")]
    EffectError {
        message: String,
        line: usize,
        column: usize,
        span: Span,
    },
    
    #[error("Codegen error: {message}")]
    CodegenError {
        message: String,
    },
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Internal compiler error: {0}")]
    InternalError(String),
}

impl CompilerError {
    pub fn lexer_error(message: impl Into<String>, span: Span) -> Self {
        Self::LexerError {
            message: message.into(),
            line: span.line,
            column: span.column,
            span,
        }
    }
    
    pub fn parser_error(message: impl Into<String>, span: Span) -> Self {
        Self::ParserError {
            message: message.into(),
            line: span.line,
            column: span.column,
            span,
        }
    }
    
    pub fn type_error(message: impl Into<String>, span: Span) -> Self {
        Self::TypeError {
            message: message.into(),
            line: span.line,
            column: span.column,
            span,
        }
    }
    
    pub fn effect_error(message: impl Into<String>, span: Span) -> Self {
        Self::EffectError {
            message: message.into(),
            line: span.line,
            column: span.column,
            span,
        }
    }
    
    pub fn codegen_error(message: impl Into<String>) -> Self {
        Self::CodegenError {
            message: message.into(),
        }
    }
    
    pub fn internal_error(message: impl Into<String>) -> Self {
        Self::InternalError(message.into())
    }
}

/// Format error with source context
pub fn format_error(error: &CompilerError, source: &str, filename: &str) -> String {
    match error {
        CompilerError::LexerError { message, line, column, span } |
        CompilerError::ParserError { message, line, column, span } |
        CompilerError::TypeError { message, line, column, span } |
        CompilerError::EffectError { message, line, column, span } => {
            format_error_with_context(message, *line, *column, *span, source, filename)
        }
        _ => error.to_string(),
    }
}

fn format_error_with_context(
    message: &str,
    line: usize,
    column: usize,
    span: Span,
    source: &str,
    filename: &str,
) -> String {
    let lines: Vec<&str> = source.lines().collect();
    
    if line == 0 || line > lines.len() {
        return format!("Error in {}: {}", filename, message);
    }
    
    let source_line = lines[line - 1];
    let pointer = " ".repeat(column.saturating_sub(1)) + "^";
    
    format!(
        "Error in {}:{}:{}\n  {}\n\n  {}\n  {}\n",
        filename, line, column, message, source_line, pointer
    )
}
