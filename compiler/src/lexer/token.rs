//! Token definitions for KIRU-LANG

use crate::error::Span;
use logos::Logos;

/// Token type with associated data
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    pub lexeme: String,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span, lexeme: String) -> Self {
        Self { kind, span, lexeme }
    }
}

/// Token kinds recognized by the lexer
#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(skip r"[ \t\r\n\f]+")]  // Skip whitespace
#[logos(skip r"//[^\n]*")]      // Skip single-line comments
#[logos(skip r"/\*([^*]|\*[^/])*\*/")]  // Skip multi-line comments
pub enum TokenKind {
    // Keywords - Function and Structure
    #[token("DEF")]
    Def,
    #[token("INPUT")]
    Input,
    #[token("OUTPUT")]
    Output,
    #[token("SIDE_EFFECTS")]
    SideEffects,
    #[token("STEPS")]
    Steps,
    #[token("RETURN")]
    Return,
    
    // Keywords - Variables
    #[token("SET")]
    Set,
    #[token("SET_MUT")]
    SetMut,
    #[token("UPDATE")]
    Update,
    
    // Keywords - Control Flow
    #[token("IF")]
    If,
    #[token("THEN")]
    Then,
    #[token("ELSE")]
    Else,
    #[token("MATCH")]
    Match,
    #[token("CASE")]
    Case,
    #[token("DEFAULT")]
    Default,
    
    // Keywords - Loops
    #[token("REPEAT")]
    Repeat,
    #[token("WHILE")]
    While,
    #[token("FOR_EACH")]
    ForEach,
    #[token("IN")]
    In,
    #[token("BODY")]
    Body,
    
    // Keywords - Error Handling
    #[token("TRY")]
    Try,
    #[token("ON_ERROR")]
    OnError,
    #[token("ON_FAIL")]
    OnFail,
    #[token("VALIDATE")]
    Validate,
    
    // Keywords - Types
    #[token("STRUCT")]
    Struct,
    #[token("ENUM")]
    Enum,
    #[token("TYPE")]
    Type,
    
    // Keywords - Modules
    #[token("MODULE")]
    Module,
    #[token("IMPORT")]
    Import,
    #[token("EXPORT")]
    Export,
    #[token("AS")]
    As,
    
    // Keywords - Async
    #[token("AWAIT")]
    Await,
    #[token("PROMISE")]
    Promise,
    #[token("STREAM")]
    Stream,
    
    // Keywords - Verification
    #[token("VERIFY")]
    Verify,
    
    // Primitive Types
    #[token("INT")]
    Int,
    #[token("FLOAT")]
    Float,
    #[token("BOOL")]
    Bool,
    #[token("CHAR")]
    Char,
    #[token("STRING")]
    String,
    #[token("BYTE")]
    Byte,
    #[token("NULL")]
    Null,
    #[token("UUID")]
    Uuid,
    
    // Composite Types
    #[token("LIST")]
    List,
    #[token("MAP")]
    Map,
    #[token("SET")]
    SetType,
    #[token("TUPLE")]
    Tuple,
    #[token("OPTIONAL")]
    Optional,
    #[token("RESULT")]
    Result,
    #[token("FUNC")]
    Func,
    #[token("ERROR")]
    Error,
    
    // Boolean Literals
    #[token("TRUE")]
    True,
    #[token("FALSE")]
    False,
    
    // Optional/Result Constructors
    #[token("SOME")]
    Some,
    #[token("NONE")]
    None,
    #[token("OK")]
    Ok,
    #[token("ERR")]
    Err,
    
    // Logical Operators
    #[token("AND")]
    And,
    #[token("OR")]
    Or,
    #[token("NOT")]
    Not,
    
    // Arithmetic Operators
    #[token("ADD")]
    Add,
    #[token("SUB")]
    Sub,
    #[token("MUL")]
    Mul,
    #[token("DIV")]
    Div,
    #[token("MOD")]
    Mod,
    #[token("POW")]
    Pow,
    #[token("NEG")]
    Neg,
    
    // Comparison Operators
    #[token("EQ")]
    Eq,
    #[token("NEQ")]
    Neq,
    #[token("LT")]
    Lt,
    #[token("LTE")]
    Lte,
    #[token("GT")]
    Gt,
    #[token("GTE")]
    Gte,
    
    // String Operations
    #[token("STR")]
    Str,
    
    // Side Effect Categories
    #[token("IO")]
    Io,
    #[token("DB")]
    Db,
    #[token("NET")]
    Net,
    #[token("FS")]
    Fs,
    #[token("RANDOM")]
    Random,
    #[token("TIME")]
    Time,
    #[token("ENV")]
    Env,
    #[token("READ")]
    Read,
    #[token("WRITE")]
    Write,
    
    // Identifiers and Literals
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*")]
    Identifier,
    
    #[regex(r"-?[0-9]+")]
    IntLiteral,
    
    #[regex(r"-?[0-9]+\.[0-9]+([eE][+-]?[0-9]+)?")]
    FloatLiteral,
    
    #[regex(r#""([^"\\]|\\["\\nrt0]|\\u[0-9a-fA-F]{4})*""#)]
    StringLiteral,
    
    #[regex(r"'([^'\\]|\\['\\nrt0]|\\u[0-9a-fA-F]{4})'")]
    CharLiteral,
    
    // Delimiters
    #[token("(")]
    LeftParen,
    #[token(")")]
    RightParen,
    #[token("[")]
    LeftBracket,
    #[token("]")]
    RightBracket,
    #[token("{")]
    LeftBrace,
    #[token("}")]
    RightBrace,
    
    // Punctuation
    #[token(",")]
    Comma,
    #[token(":")]
    Colon,
    #[token(".")]
    Dot,
    #[token("..")]
    DotDot,
    #[token("=")]
    Equals,
    #[token("->")]
    Arrow,
    
    // End of file
    Eof,
    
    // Error token
    #[error]
    Error,
}

impl TokenKind {
    pub fn is_keyword(&self) -> bool {
        matches!(
            self,
            TokenKind::Def
                | TokenKind::Input
                | TokenKind::Output
                | TokenKind::SideEffects
                | TokenKind::Steps
                | TokenKind::Return
                | TokenKind::Set
                | TokenKind::SetMut
                | TokenKind::Update
                | TokenKind::If
                | TokenKind::Then
                | TokenKind::Else
                | TokenKind::Match
                | TokenKind::Case
                | TokenKind::Default
                | TokenKind::Repeat
                | TokenKind::While
                | TokenKind::ForEach
                | TokenKind::In
                | TokenKind::Body
                | TokenKind::Try
                | TokenKind::OnError
                | TokenKind::OnFail
                | TokenKind::Validate
                | TokenKind::Struct
                | TokenKind::Enum
                | TokenKind::Type
                | TokenKind::Module
                | TokenKind::Import
                | TokenKind::Export
                | TokenKind::As
                | TokenKind::Await
                | TokenKind::Promise
                | TokenKind::Stream
                | TokenKind::Verify
        )
    }
    
    pub fn is_type_keyword(&self) -> bool {
        matches!(
            self,
            TokenKind::Int
                | TokenKind::Float
                | TokenKind::Bool
                | TokenKind::Char
                | TokenKind::String
                | TokenKind::Byte
                | TokenKind::Null
                | TokenKind::Uuid
                | TokenKind::List
                | TokenKind::Map
                | TokenKind::SetType
                | TokenKind::Tuple
                | TokenKind::Optional
                | TokenKind::Result
                | TokenKind::Func
                | TokenKind::Error
        )
    }
    
    pub fn is_operator(&self) -> bool {
        matches!(
            self,
            TokenKind::Add
                | TokenKind::Sub
                | TokenKind::Mul
                | TokenKind::Div
                | TokenKind::Mod
                | TokenKind::Pow
                | TokenKind::Neg
                | TokenKind::Eq
                | TokenKind::Neq
                | TokenKind::Lt
                | TokenKind::Lte
                | TokenKind::Gt
                | TokenKind::Gte
                | TokenKind::And
                | TokenKind::Or
                | TokenKind::Not
        )
    }
}

impl std::fmt::Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenKind::Identifier => write!(f, "identifier"),
            TokenKind::IntLiteral => write!(f, "integer literal"),
            TokenKind::FloatLiteral => write!(f, "float literal"),
            TokenKind::StringLiteral => write!(f, "string literal"),
            TokenKind::CharLiteral => write!(f, "char literal"),
            TokenKind::Eof => write!(f, "end of file"),
            TokenKind::Error => write!(f, "error"),
            _ => write!(f, "{:?}", self),
        }
    }
}
