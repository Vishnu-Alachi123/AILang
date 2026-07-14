//! Abstract Syntax Tree (AST) definitions for KIRU-LANG

use crate::error::Span;

/// Top-level program
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub module: Option<ModuleDecl>,
    pub imports: Vec<ImportStmt>,
    pub definitions: Vec<Definition>,
    pub exports: Vec<ExportStmt>,
}

/// Module declaration
#[derive(Debug, Clone, PartialEq)]
pub struct ModuleDecl {
    pub name: String,
    pub span: Span,
}

/// Import statement
#[derive(Debug, Clone, PartialEq)]
pub struct ImportStmt {
    pub path: Vec<String>,
    pub alias: Option<String>,
    pub symbols: Option<Vec<String>>,
    pub span: Span,
}

/// Export statement
#[derive(Debug, Clone, PartialEq)]
pub struct ExportStmt {
    pub name: String,
    pub span: Span,
}

/// Top-level definition
#[derive(Debug, Clone, PartialEq)]
pub enum Definition {
    Function(FunctionDef),
    Struct(StructDef),
    Enum(EnumDef),
}

/// Function definition
#[derive(Debug, Clone, PartialEq)]
pub struct FunctionDef {
    pub name: String,
    pub type_params: Vec<TypeParam>,
    pub input: Vec<Parameter>,
    pub output: TypeExpr,
    pub side_effects: Vec<SideEffect>,
    pub steps: Vec<Expr>,
    pub span: Span,
}

/// Type parameter
#[derive(Debug, Clone, PartialEq)]
pub struct TypeParam {
    pub name: String,
    pub span: Span,
}

/// Function parameter
#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub ty: TypeExpr,
    pub span: Span,
}

/// Side effect
#[derive(Debug, Clone, PartialEq)]
pub struct SideEffect {
    pub category: String,
    pub operation: String,
    pub span: Span,
}

/// Type expression
#[derive(Debug, Clone, PartialEq)]
pub enum TypeExpr {
    Primitive {
        name: String,
        range: Option<(i64, i64)>,
        span: Span,
    },
    Composite {
        name: String,
        args: Vec<TypeExpr>,
        span: Span,
    },
    Identifier {
        name: String,
        span: Span,
    },
}

/// Struct definition
#[derive(Debug, Clone, PartialEq)]
pub struct StructDef {
    pub name: String,
    pub fields: Vec<FieldDecl>,
    pub span: Span,
}

/// Field declaration
#[derive(Debug, Clone, PartialEq)]
pub struct FieldDecl {
    pub name: String,
    pub ty: TypeExpr,
    pub span: Span,
}

/// Enum definition
#[derive(Debug, Clone, PartialEq)]
pub struct EnumDef {
    pub name: String,
    pub variants: Vec<EnumVariant>,
    pub span: Span,
}

/// Enum variant
#[derive(Debug, Clone, PartialEq)]
pub struct EnumVariant {
    pub name: String,
    pub data: Option<VariantData>,
    pub span: Span,
}

/// Variant data
#[derive(Debug, Clone, PartialEq)]
pub enum VariantData {
    Tuple(TypeExpr),
    Struct(Vec<FieldDecl>),
}

/// Expression
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Literal(Literal),
    Identifier {
        name: String,
        span: Span,
    },
    FunctionCall {
        name: String,
        args: Vec<Expr>,
        span: Span,
    },
    If {
        condition: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Option<Box<Expr>>,
        span: Span,
    },
    Match {
        value: Box<Expr>,
        cases: Vec<MatchCase>,
        span: Span,
    },
    Set {
        name: String,
        value: Box<Expr>,
        mutable: bool,
        span: Span,
    },
    Update {
        name: String,
        value: Box<Expr>,
        span: Span,
    },
    Return {
        value: Box<Expr>,
        span: Span,
    },
    StructInit {
        name: String,
        fields: Vec<(String, Expr)>,
        span: Span,
    },
    EnumInit {
        enum_name: String,
        variant: String,
        data: Option<Box<Expr>>,
        span: Span,
    },
    Verify {
        steps: Vec<Expr>,
        span: Span,
    },
}

/// Literal value
#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Int {
        value: i64,
        span: Span,
    },
    Float {
        value: f64,
        span: Span,
    },
    Bool {
        value: bool,
        span: Span,
    },
    String {
        value: String,
        span: Span,
    },
    Char {
        value: char,
        span: Span,
    },
    Null {
        span: Span,
    },
    List {
        elements: Vec<Expr>,
        span: Span,
    },
    Map {
        entries: Vec<(Expr, Expr)>,
        span: Span,
    },
    Set {
        elements: Vec<Expr>,
        span: Span,
    },
    Tuple {
        elements: Vec<Expr>,
        span: Span,
    },
}

/// Match case
#[derive(Debug, Clone, PartialEq)]
pub struct MatchCase {
    pub pattern: Pattern,
    pub expr: Expr,
    pub span: Span,
}

/// Pattern
#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
    Literal(Literal),
    Identifier {
        name: String,
        span: Span,
    },
    Struct {
        name: String,
        fields: Vec<(String, Pattern)>,
        span: Span,
    },
    Enum {
        enum_name: String,
        variant: String,
        data: Option<Box<Pattern>>,
        span: Span,
    },
    Wildcard {
        span: Span,
    },
}
