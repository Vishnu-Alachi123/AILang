//! Recursive-descent parser for KIRU-LANG
//!
//! Turns a token stream from the lexer into an [`ast::Program`]. The grammar is
//! deliberately keyword-heavy and prefix-oriented so that programs are
//! unambiguous to both humans and language models, e.g.
//!
//! ```text
//! DEF add {
//!   INPUT: (a:INT, b:INT)
//!   OUTPUT: INT
//!   SIDE_EFFECTS: []
//!   STEPS: [ RETURN ADD(a, b) ]
//! }
//! ```
//!
//! The parser supports the core language: module/imports/exports, function,
//! struct and enum definitions, and expressions (literals, identifiers,
//! builtin/user calls, lists, `IF`, `MATCH`, `SET`/`SET_MUT`, `UPDATE`,
//! `RETURN`, `VERIFY`, and struct/enum construction). Lambdas and generic type
//! parameters are reserved for future work and are reported as errors rather
//! than silently ignored.

pub mod ast;

pub use ast::*;

use crate::error::{CompilerError, Result, Span};
use crate::lexer::{Token, TokenKind};

/// Parse a token stream into a [`Program`].
pub fn parse(tokens: Vec<Token>, _filename: &str) -> Result<Program> {
    Parser::new(tokens).parse_program()
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    // ---- cursor helpers -------------------------------------------------

    fn peek(&self) -> &Token {
        // The lexer always appends an Eof, so indexing the last token is safe.
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn peek_kind(&self) -> TokenKind {
        self.peek().kind.clone()
    }

    fn at_end(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::Eof)
    }

    fn span(&self) -> Span {
        self.peek().span
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        tok
    }

    fn check(&self, kind: &TokenKind) -> bool {
        &self.peek_kind() == kind
    }

    fn match_token(&mut self, kind: &TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, kind: TokenKind) -> Result<Token> {
        if self.check(&kind) {
            Ok(self.advance())
        } else {
            Err(CompilerError::parser_error(
                format!("expected {}, found {}", kind, self.peek_kind()),
                self.span(),
            ))
        }
    }

    /// Consume an identifier and return its lexeme.
    fn expect_ident(&mut self) -> Result<(String, Span)> {
        if self.check(&TokenKind::Identifier) {
            let tok = self.advance();
            Ok((tok.lexeme, tok.span))
        } else {
            Err(CompilerError::parser_error(
                format!("expected identifier, found {}", self.peek_kind()),
                self.span(),
            ))
        }
    }

    // ---- top level ------------------------------------------------------

    fn parse_program(&mut self) -> Result<Program> {
        let mut module = None;
        let mut imports = Vec::new();
        let mut definitions = Vec::new();
        let mut exports = Vec::new();

        if self.check(&TokenKind::Module) {
            module = Some(self.parse_module()?);
        }

        loop {
            match self.peek_kind() {
                TokenKind::Eof => break,
                TokenKind::Import => imports.push(self.parse_import()?),
                TokenKind::Export => exports.push(self.parse_export()?),
                TokenKind::Def => definitions.push(Definition::Function(self.parse_function()?)),
                TokenKind::Struct => definitions.push(Definition::Struct(self.parse_struct()?)),
                TokenKind::Enum => definitions.push(Definition::Enum(self.parse_enum()?)),
                other => {
                    return Err(CompilerError::parser_error(
                        format!("expected a top-level definition (DEF/STRUCT/ENUM/IMPORT/EXPORT), found {}", other),
                        self.span(),
                    ))
                }
            }
        }

        Ok(Program { module, imports, definitions, exports })
    }

    fn parse_module(&mut self) -> Result<ModuleDecl> {
        let span = self.span();
        self.expect(TokenKind::Module)?;
        let (name, _) = self.expect_ident()?;
        Ok(ModuleDecl { name, span })
    }

    fn parse_import(&mut self) -> Result<ImportStmt> {
        let span = self.span();
        self.expect(TokenKind::Import)?;
        // path: ident (. ident)*
        let mut path = Vec::new();
        let (first, _) = self.expect_ident()?;
        path.push(first);
        while self.match_token(&TokenKind::Dot) {
            let (seg, _) = self.expect_ident()?;
            path.push(seg);
        }
        let mut alias = None;
        if self.match_token(&TokenKind::As) {
            let (a, _) = self.expect_ident()?;
            alias = Some(a);
        }
        Ok(ImportStmt { path, alias, symbols: None, span })
    }

    fn parse_export(&mut self) -> Result<ExportStmt> {
        let span = self.span();
        self.expect(TokenKind::Export)?;
        let (name, _) = self.expect_ident()?;
        Ok(ExportStmt { name, span })
    }

    // ---- definitions ----------------------------------------------------

    fn parse_function(&mut self) -> Result<FunctionDef> {
        let span = self.span();
        self.expect(TokenKind::Def)?;
        let (name, _) = self.expect_ident()?;
        self.expect(TokenKind::LeftBrace)?;

        let mut input = Vec::new();
        let mut output = None;
        let mut side_effects = Vec::new();
        let mut steps = Vec::new();

        while !self.check(&TokenKind::RightBrace) && !self.at_end() {
            match self.peek_kind() {
                TokenKind::Input => {
                    self.advance();
                    self.expect(TokenKind::Colon)?;
                    input = self.parse_parameters()?;
                }
                TokenKind::Output => {
                    self.advance();
                    self.expect(TokenKind::Colon)?;
                    output = Some(self.parse_type()?);
                }
                TokenKind::SideEffects => {
                    self.advance();
                    self.expect(TokenKind::Colon)?;
                    side_effects = self.parse_side_effects()?;
                }
                TokenKind::Steps => {
                    self.advance();
                    self.expect(TokenKind::Colon)?;
                    steps = self.parse_step_block()?;
                }
                other => {
                    return Err(CompilerError::parser_error(
                        format!("expected INPUT/OUTPUT/SIDE_EFFECTS/STEPS inside function body, found {}", other),
                        self.span(),
                    ))
                }
            }
        }
        self.expect(TokenKind::RightBrace)?;

        let output = output.unwrap_or(TypeExpr::Primitive {
            name: "NULL".to_string(),
            range: None,
            span,
        });

        Ok(FunctionDef {
            name,
            type_params: Vec::new(),
            input,
            output,
            side_effects,
            steps,
            span,
        })
    }

    fn parse_parameters(&mut self) -> Result<Vec<Parameter>> {
        self.expect(TokenKind::LeftParen)?;
        let mut params = Vec::new();
        while !self.check(&TokenKind::RightParen) && !self.at_end() {
            let (pname, pspan) = self.expect_ident()?;
            self.expect(TokenKind::Colon)?;
            let ty = self.parse_type()?;
            params.push(Parameter { name: pname, ty, span: pspan });
            if !self.match_token(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(TokenKind::RightParen)?;
        Ok(params)
    }

    fn parse_side_effects(&mut self) -> Result<Vec<SideEffect>> {
        self.expect(TokenKind::LeftBracket)?;
        let mut effects = Vec::new();
        while !self.check(&TokenKind::RightBracket) && !self.at_end() {
            let span = self.span();
            let category = self.advance().lexeme;
            let operation = if self.match_token(&TokenKind::Dot) {
                self.advance().lexeme
            } else {
                String::new()
            };
            effects.push(SideEffect { category, operation, span });
            if !self.match_token(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(TokenKind::RightBracket)?;
        Ok(effects)
    }

    fn parse_step_block(&mut self) -> Result<Vec<Expr>> {
        self.expect(TokenKind::LeftBracket)?;
        let mut steps = Vec::new();
        while !self.check(&TokenKind::RightBracket) && !self.at_end() {
            steps.push(self.parse_expr()?);
            // Steps may optionally be comma-separated.
            let _ = self.match_token(&TokenKind::Comma);
        }
        self.expect(TokenKind::RightBracket)?;
        Ok(steps)
    }

    fn parse_struct(&mut self) -> Result<StructDef> {
        let span = self.span();
        self.expect(TokenKind::Struct)?;
        let (name, _) = self.expect_ident()?;
        self.expect(TokenKind::LeftBrace)?;
        let mut fields = Vec::new();
        while !self.check(&TokenKind::RightBrace) && !self.at_end() {
            let (fname, fspan) = self.expect_ident()?;
            self.expect(TokenKind::Colon)?;
            let ty = self.parse_type()?;
            fields.push(FieldDecl { name: fname, ty, span: fspan });
            let _ = self.match_token(&TokenKind::Comma);
        }
        self.expect(TokenKind::RightBrace)?;
        Ok(StructDef { name, fields, span })
    }

    fn parse_enum(&mut self) -> Result<EnumDef> {
        let span = self.span();
        self.expect(TokenKind::Enum)?;
        let (name, _) = self.expect_ident()?;
        self.expect(TokenKind::LeftBrace)?;
        let mut variants = Vec::new();
        while !self.check(&TokenKind::RightBrace) && !self.at_end() {
            let (vname, vspan) = self.expect_ident()?;
            let data = if self.check(&TokenKind::LeftParen) {
                self.advance();
                let ty = self.parse_type()?;
                self.expect(TokenKind::RightParen)?;
                Some(VariantData::Tuple(ty))
            } else {
                None
            };
            variants.push(EnumVariant { name: vname, data, span: vspan });
            let _ = self.match_token(&TokenKind::Comma);
        }
        self.expect(TokenKind::RightBrace)?;
        Ok(EnumDef { name, variants, span })
    }

    // ---- types ----------------------------------------------------------

    fn parse_type(&mut self) -> Result<TypeExpr> {
        let span = self.span();
        let kind = self.peek_kind();

        if kind.is_type_keyword() {
            let name = self.advance().lexeme;
            // Composite types carry parenthesised type arguments, e.g. LIST(INT).
            if self.check(&TokenKind::LeftParen) {
                self.advance();
                let mut args = Vec::new();
                while !self.check(&TokenKind::RightParen) && !self.at_end() {
                    args.push(self.parse_type()?);
                    if !self.match_token(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(TokenKind::RightParen)?;
                return Ok(TypeExpr::Composite { name, args, span });
            }
            return Ok(TypeExpr::Primitive { name, range: None, span });
        }

        if self.check(&TokenKind::Identifier) {
            let name = self.advance().lexeme;
            return Ok(TypeExpr::Identifier { name, span });
        }

        Err(CompilerError::parser_error(
            format!("expected a type, found {}", kind),
            span,
        ))
    }

    // ---- expressions ----------------------------------------------------

    fn parse_expr(&mut self) -> Result<Expr> {
        let span = self.span();
        match self.peek_kind() {
            TokenKind::Return => {
                self.advance();
                let value = Box::new(self.parse_expr()?);
                Ok(Expr::Return { value, span })
            }
            TokenKind::Set => self.parse_set(false),
            TokenKind::SetMut => self.parse_set(true),
            TokenKind::Update => self.parse_update(),
            TokenKind::If => self.parse_if(),
            TokenKind::Match => self.parse_match(),
            TokenKind::Verify => {
                self.advance();
                let steps = self.parse_step_block()?;
                Ok(Expr::Verify { steps, span })
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_set(&mut self, mutable: bool) -> Result<Expr> {
        let span = self.span();
        self.advance(); // SET / SET_MUT
        // Both `SET(x = expr)` and `SET x = expr` are accepted.
        let paren = self.match_token(&TokenKind::LeftParen);
        let (name, _) = self.expect_ident()?;
        self.expect(TokenKind::Equals)?;
        let value = Box::new(self.parse_expr()?);
        if paren {
            self.expect(TokenKind::RightParen)?;
        }
        Ok(Expr::Set { name, value, mutable, span })
    }

    fn parse_update(&mut self) -> Result<Expr> {
        let span = self.span();
        self.advance(); // UPDATE
        let paren = self.match_token(&TokenKind::LeftParen);
        let (name, _) = self.expect_ident()?;
        self.expect(TokenKind::Equals)?;
        let value = Box::new(self.parse_expr()?);
        if paren {
            self.expect(TokenKind::RightParen)?;
        }
        Ok(Expr::Update { name, value, span })
    }

    fn parse_if(&mut self) -> Result<Expr> {
        let span = self.span();
        self.advance(); // IF
        self.expect(TokenKind::LeftParen)?;
        let condition = Box::new(self.parse_expr()?);
        self.expect(TokenKind::Comma)?;
        self.expect(TokenKind::Then)?;
        self.expect(TokenKind::Colon)?;
        let then_expr = Box::new(self.parse_expr()?);
        let else_expr = if self.match_token(&TokenKind::Comma) {
            self.expect(TokenKind::Else)?;
            self.expect(TokenKind::Colon)?;
            Some(Box::new(self.parse_expr()?))
        } else {
            None
        };
        self.expect(TokenKind::RightParen)?;
        Ok(Expr::If { condition, then_expr, else_expr, span })
    }

    fn parse_match(&mut self) -> Result<Expr> {
        let span = self.span();
        self.advance(); // MATCH
        self.expect(TokenKind::LeftParen)?;
        let value = Box::new(self.parse_expr()?);
        self.expect(TokenKind::Comma)?;
        self.expect(TokenKind::LeftBracket)?;
        let mut cases = Vec::new();
        while !self.check(&TokenKind::RightBracket) && !self.at_end() {
            let case_span = self.span();
            let pattern = if self.match_token(&TokenKind::Default) {
                Pattern::Wildcard { span: case_span }
            } else {
                self.expect(TokenKind::Case)?;
                self.expect(TokenKind::LeftParen)?;
                let p = self.parse_pattern()?;
                self.expect(TokenKind::RightParen)?;
                p
            };
            self.expect(TokenKind::Colon)?;
            let expr = self.parse_expr()?;
            cases.push(MatchCase { pattern, expr, span: case_span });
            let _ = self.match_token(&TokenKind::Comma);
        }
        self.expect(TokenKind::RightBracket)?;
        self.expect(TokenKind::RightParen)?;
        Ok(Expr::Match { value, cases, span })
    }

    fn parse_pattern(&mut self) -> Result<Pattern> {
        let span = self.span();
        match self.peek_kind() {
            TokenKind::IntLiteral
            | TokenKind::FloatLiteral
            | TokenKind::StringLiteral
            | TokenKind::CharLiteral
            | TokenKind::True
            | TokenKind::False => Ok(Pattern::Literal(self.parse_literal()?)),
            TokenKind::Identifier => {
                let name = self.advance().lexeme;
                if name == "_" {
                    Ok(Pattern::Wildcard { span })
                } else {
                    Ok(Pattern::Identifier { name, span })
                }
            }
            other => Err(CompilerError::parser_error(
                format!("unsupported pattern starting with {}", other),
                span,
            )),
        }
    }

    /// Primary expressions: literals, identifiers, calls, lists, constructors.
    fn parse_primary(&mut self) -> Result<Expr> {
        let span = self.span();
        let kind = self.peek_kind();

        // Literals
        if matches!(
            kind,
            TokenKind::IntLiteral
                | TokenKind::FloatLiteral
                | TokenKind::StringLiteral
                | TokenKind::CharLiteral
                | TokenKind::True
                | TokenKind::False
                | TokenKind::Null
        ) {
            return Ok(Expr::Literal(self.parse_literal()?));
        }

        // List literal: [ e, e, ... ]
        if kind == TokenKind::LeftBracket {
            self.advance();
            let mut elements = Vec::new();
            while !self.check(&TokenKind::RightBracket) && !self.at_end() {
                elements.push(self.parse_expr()?);
                if !self.match_token(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(TokenKind::RightBracket)?;
            return Ok(Expr::Literal(Literal::List { elements, span }));
        }

        // Builtin operators used in call position: ADD(a, b), NOT(x), EQ(a, b)...
        if kind.is_operator() || matches!(kind, TokenKind::Str) {
            let name = self.advance().lexeme;
            let args = self.parse_call_args()?;
            return Ok(Expr::FunctionCall { name, args, span });
        }

        // Optional/Result constructors: SOME(x), NONE, OK(x), ERR(x)
        if matches!(kind, TokenKind::Some | TokenKind::Ok | TokenKind::Err) {
            let name = self.advance().lexeme;
            let args = if self.check(&TokenKind::LeftParen) {
                self.parse_call_args()?
            } else {
                Vec::new()
            };
            return Ok(Expr::FunctionCall { name, args, span });
        }
        if kind == TokenKind::None {
            self.advance();
            return Ok(Expr::FunctionCall { name: "NONE".to_string(), args: Vec::new(), span });
        }

        // Identifier: bare variable, function call, or struct init.
        if kind == TokenKind::Identifier {
            let name = self.advance().lexeme;
            if self.check(&TokenKind::LeftParen) {
                let args = self.parse_call_args()?;
                return Ok(Expr::FunctionCall { name, args, span });
            }
            // Struct init `Name { field: expr, ... }` — only when the name is
            // capitalised, so we don't confuse it with a block.
            if self.check(&TokenKind::LeftBrace)
                && name.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)
            {
                return self.parse_struct_init(name, span);
            }
            return Ok(Expr::Identifier { name, span });
        }

        Err(CompilerError::parser_error(
            format!("unexpected token in expression: {}", kind),
            span,
        ))
    }

    fn parse_struct_init(&mut self, name: String, span: Span) -> Result<Expr> {
        self.expect(TokenKind::LeftBrace)?;
        let mut fields = Vec::new();
        while !self.check(&TokenKind::RightBrace) && !self.at_end() {
            let (fname, _) = self.expect_ident()?;
            self.expect(TokenKind::Colon)?;
            let val = self.parse_expr()?;
            fields.push((fname, val));
            let _ = self.match_token(&TokenKind::Comma);
        }
        self.expect(TokenKind::RightBrace)?;
        Ok(Expr::StructInit { name, fields, span })
    }

    fn parse_call_args(&mut self) -> Result<Vec<Expr>> {
        self.expect(TokenKind::LeftParen)?;
        let mut args = Vec::new();
        while !self.check(&TokenKind::RightParen) && !self.at_end() {
            args.push(self.parse_expr()?);
            if !self.match_token(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(TokenKind::RightParen)?;
        Ok(args)
    }

    fn parse_literal(&mut self) -> Result<Literal> {
        let span = self.span();
        let tok = self.advance();
        match tok.kind {
            TokenKind::IntLiteral => {
                let value = tok.lexeme.parse::<i64>().map_err(|_| {
                    CompilerError::parser_error(format!("invalid integer literal '{}'", tok.lexeme), span)
                })?;
                Ok(Literal::Int { value, span })
            }
            TokenKind::FloatLiteral => {
                let value = tok.lexeme.parse::<f64>().map_err(|_| {
                    CompilerError::parser_error(format!("invalid float literal '{}'", tok.lexeme), span)
                })?;
                Ok(Literal::Float { value, span })
            }
            TokenKind::StringLiteral => {
                let value = unquote_string(&tok.lexeme);
                Ok(Literal::String { value, span })
            }
            TokenKind::CharLiteral => {
                let value = unquote_char(&tok.lexeme).ok_or_else(|| {
                    CompilerError::parser_error(format!("invalid char literal '{}'", tok.lexeme), span)
                })?;
                Ok(Literal::Char { value, span })
            }
            TokenKind::True => Ok(Literal::Bool { value: true, span }),
            TokenKind::False => Ok(Literal::Bool { value: false, span }),
            TokenKind::Null => Ok(Literal::Null { span }),
            other => Err(CompilerError::parser_error(
                format!("expected a literal, found {}", other),
                span,
            )),
        }
    }
}

/// Strip surrounding quotes and decode common escape sequences.
fn unquote_string(raw: &str) -> String {
    let inner = raw.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(raw);
    decode_escapes(inner)
}

fn unquote_char(raw: &str) -> Option<char> {
    let inner = raw.strip_prefix('\'').and_then(|s| s.strip_suffix('\''))?;
    decode_escapes(inner).chars().next()
}

fn decode_escapes(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('0') => out.push('\0'),
                Some('\\') => out.push('\\'),
                Some('"') => out.push('"'),
                Some('\'') => out.push('\''),
                Some(other) => out.push(other),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;

    fn parse_src(src: &str) -> Program {
        let tokens = lex(src, "test.kiru").expect("lex ok");
        parse(tokens, "test.kiru").expect("parse ok")
    }

    #[test]
    fn parse_simple_function() {
        let program = parse_src(
            r#"
            DEF add {
              INPUT: (a:INT, b:INT)
              OUTPUT: INT
              SIDE_EFFECTS: []
              STEPS: [ RETURN ADD(a, b) ]
            }
            "#,
        );
        assert_eq!(program.definitions.len(), 1);
        match &program.definitions[0] {
            Definition::Function(f) => {
                assert_eq!(f.name, "add");
                assert_eq!(f.input.len(), 2);
                assert_eq!(f.steps.len(), 1);
                assert!(matches!(f.steps[0], Expr::Return { .. }));
            }
            _ => panic!("expected function"),
        }
    }

    #[test]
    fn parse_if_and_set() {
        let program = parse_src(
            r#"
            DEF f {
              INPUT: (x:INT)
              OUTPUT: INT
              SIDE_EFFECTS: []
              STEPS: [
                SET(y = ADD(x, 1))
                RETURN IF(GT(y, 10), THEN: y, ELSE: 0)
              ]
            }
            "#,
        );
        match &program.definitions[0] {
            Definition::Function(f) => {
                assert_eq!(f.steps.len(), 2);
                assert!(matches!(f.steps[0], Expr::Set { .. }));
            }
            _ => panic!("expected function"),
        }
    }

    #[test]
    fn parse_struct_and_enum() {
        let program = parse_src(
            r#"
            STRUCT Point { x:INT, y:INT }
            ENUM Shape { Circle(INT), Square(INT) }
            "#,
        );
        assert_eq!(program.definitions.len(), 2);
        assert!(matches!(program.definitions[0], Definition::Struct(_)));
        assert!(matches!(program.definitions[1], Definition::Enum(_)));
    }

    #[test]
    fn parse_module_and_exports() {
        let program = parse_src(
            r#"
            MODULE mymod
            DEF main { INPUT: () OUTPUT: INT SIDE_EFFECTS: [] STEPS: [ RETURN 1 ] }
            EXPORT main
            "#,
        );
        assert_eq!(program.module.as_ref().unwrap().name, "mymod");
        assert_eq!(program.exports.len(), 1);
    }
}
