//! Tree-walking interpreter for KIRU-LANG.
//!
//! This is the default execution backend. It runs a verified program directly
//! without needing LLVM, which keeps the toolchain buildable and testable
//! everywhere. The optional `llvm` feature adds native code generation on top
//! of the same checked AST.
//!
//! Supported: function definitions and calls, the builtin arithmetic /
//! comparison / logical operators, `IF`, `MATCH`, `SET`/`SET_MUT`/`UPDATE`,
//! `RETURN`, lists, and the `PRINT` builtin. Structs, enums, closures and the
//! effect system are represented in the AST but only partially executed; see
//! the README for the current support matrix.

use std::collections::HashMap;
use std::fmt;

use crate::effectchecker::VerifiedProgram;
use crate::error::{CompilerError, Result};
use crate::parser::ast::*;

/// A runtime value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    Char(char),
    Null,
    List(Vec<Value>),
    /// A tagged constructor value such as `SOME(x)`, `OK(x)`, `ERR(e)`, `NONE`.
    Tagged(String, Vec<Value>),
    Struct(String, HashMap<String, Value>),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(n) => write!(f, "{}", n),
            Value::Float(x) => write!(f, "{}", x),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Str(s) => write!(f, "{}", s),
            Value::Char(c) => write!(f, "{}", c),
            Value::Null => write!(f, "NULL"),
            Value::List(items) => {
                let parts: Vec<String> = items.iter().map(|v| v.to_string()).collect();
                write!(f, "[{}]", parts.join(", "))
            }
            Value::Tagged(tag, args) => {
                if args.is_empty() {
                    write!(f, "{}", tag)
                } else {
                    let parts: Vec<String> = args.iter().map(|v| v.to_string()).collect();
                    write!(f, "{}({})", tag, parts.join(", "))
                }
            }
            Value::Struct(name, fields) => {
                let mut parts: Vec<String> =
                    fields.iter().map(|(k, v)| format!("{}: {}", k, v)).collect();
                parts.sort();
                write!(f, "{} {{ {} }}", name, parts.join(", "))
            }
        }
    }
}

/// Control-flow signal used to unwind out of a `RETURN`.
enum Flow {
    Normal(Value),
    Return(Value),
}

pub struct Interpreter<'a> {
    functions: HashMap<String, &'a FunctionDef>,
}

impl<'a> Interpreter<'a> {
    pub fn new(program: &'a VerifiedProgram) -> Self {
        let mut functions = HashMap::new();
        for def in &program.definitions {
            if let Definition::Function(f) = def {
                functions.insert(f.name.clone(), f);
            }
        }
        Self { functions }
    }

    /// Run the named entry function with the given arguments.
    pub fn run(&self, entry: &str, args: Vec<Value>) -> Result<Value> {
        let func = self.functions.get(entry).ok_or_else(|| {
            CompilerError::internal_error(format!("no function named '{}' to run", entry))
        })?;
        self.call_function(func, args)
    }

    fn call_function(&self, func: &FunctionDef, args: Vec<Value>) -> Result<Value> {
        if args.len() != func.input.len() {
            return Err(CompilerError::internal_error(format!(
                "function '{}' expects {} argument(s), got {}",
                func.name,
                func.input.len(),
                args.len()
            )));
        }
        let mut env: HashMap<String, Value> = HashMap::new();
        for (param, arg) in func.input.iter().zip(args.into_iter()) {
            env.insert(param.name.clone(), arg);
        }

        let mut last = Value::Null;
        for step in &func.steps {
            match self.eval(step, &mut env)? {
                Flow::Return(v) => return Ok(v),
                Flow::Normal(v) => last = v,
            }
        }
        Ok(last)
    }

    fn eval(&self, expr: &Expr, env: &mut HashMap<String, Value>) -> Result<Flow> {
        match expr {
            Expr::Literal(lit) => Ok(Flow::Normal(self.eval_literal(lit, env)?)),

            Expr::Identifier { name, span } => env
                .get(name)
                .cloned()
                .map(Flow::Normal)
                .ok_or_else(|| CompilerError::internal_error(format!(
                    "undefined variable '{}' at line {}",
                    name, span.line
                ))),

            Expr::Return { value, .. } => {
                let v = self.eval_value(value, env)?;
                Ok(Flow::Return(v))
            }

            Expr::Set { name, value, .. } | Expr::Update { name, value, .. } => {
                let v = self.eval_value(value, env)?;
                env.insert(name.clone(), v.clone());
                Ok(Flow::Normal(v))
            }

            Expr::If { condition, then_expr, else_expr, .. } => {
                let cond = self.eval_value(condition, env)?;
                if as_bool(&cond)? {
                    Ok(Flow::Normal(self.eval_value(then_expr, env)?))
                } else if let Some(else_expr) = else_expr {
                    Ok(Flow::Normal(self.eval_value(else_expr, env)?))
                } else {
                    Ok(Flow::Normal(Value::Null))
                }
            }

            Expr::Match { value, cases, .. } => {
                let subject = self.eval_value(value, env)?;
                for case in cases {
                    if self.pattern_matches(&case.pattern, &subject, env)? {
                        return Ok(Flow::Normal(self.eval_value(&case.expr, env)?));
                    }
                }
                Err(CompilerError::internal_error(
                    "no MATCH case matched and no DEFAULT provided".to_string(),
                ))
            }

            Expr::FunctionCall { name, args, .. } => {
                let arg_vals = args
                    .iter()
                    .map(|a| self.eval_value(a, env))
                    .collect::<Result<Vec<_>>>()?;
                Ok(Flow::Normal(self.eval_call(name, arg_vals)?))
            }

            Expr::StructInit { name, fields, .. } => {
                let mut map = HashMap::new();
                for (fname, fexpr) in fields {
                    map.insert(fname.clone(), self.eval_value(fexpr, env)?);
                }
                Ok(Flow::Normal(Value::Struct(name.clone(), map)))
            }

            Expr::EnumInit { variant, data, .. } => {
                let mut args = Vec::new();
                if let Some(d) = data {
                    args.push(self.eval_value(d, env)?);
                }
                Ok(Flow::Normal(Value::Tagged(variant.clone(), args)))
            }

            Expr::Verify { steps, .. } => {
                let mut last = Value::Null;
                for s in steps {
                    match self.eval(s, env)? {
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Normal(v) => last = v,
                    }
                }
                Ok(Flow::Normal(last))
            }
        }
    }

    /// Evaluate an expression, treating a bare `RETURN` as its value.
    fn eval_value(&self, expr: &Expr, env: &mut HashMap<String, Value>) -> Result<Value> {
        match self.eval(expr, env)? {
            Flow::Normal(v) | Flow::Return(v) => Ok(v),
        }
    }

    fn eval_literal(&self, lit: &Literal, env: &mut HashMap<String, Value>) -> Result<Value> {
        Ok(match lit {
            Literal::Int { value, .. } => Value::Int(*value),
            Literal::Float { value, .. } => Value::Float(*value),
            Literal::Bool { value, .. } => Value::Bool(*value),
            Literal::String { value, .. } => Value::Str(value.clone()),
            Literal::Char { value, .. } => Value::Char(*value),
            Literal::Null { .. } => Value::Null,
            Literal::List { elements, .. } => {
                let items = elements
                    .iter()
                    .map(|e| self.eval_value(e, env))
                    .collect::<Result<Vec<_>>>()?;
                Value::List(items)
            }
            Literal::Set { elements, .. } | Literal::Tuple { elements, .. } => {
                let items = elements
                    .iter()
                    .map(|e| self.eval_value(e, env))
                    .collect::<Result<Vec<_>>>()?;
                Value::List(items)
            }
            Literal::Map { .. } => {
                return Err(CompilerError::internal_error(
                    "map literals are not yet supported by the interpreter".to_string(),
                ))
            }
        })
    }

    fn eval_call(&self, name: &str, args: Vec<Value>) -> Result<Value> {
        // Builtin operators and helpers take priority.
        if let Some(v) = eval_builtin(name, &args)? {
            return Ok(v);
        }
        // Otherwise dispatch to a user-defined function.
        if let Some(func) = self.functions.get(name) {
            return self.call_function(func, args);
        }
        Err(CompilerError::internal_error(format!(
            "call to unknown function or operator '{}'",
            name
        )))
    }

    fn pattern_matches(
        &self,
        pattern: &Pattern,
        value: &Value,
        env: &mut HashMap<String, Value>,
    ) -> Result<bool> {
        Ok(match pattern {
            Pattern::Wildcard { .. } => true,
            Pattern::Identifier { name, .. } => {
                // Bind the matched value to the name.
                env.insert(name.clone(), value.clone());
                true
            }
            Pattern::Literal(lit) => {
                let lit_val = self.eval_literal(lit, env)?;
                lit_val == *value
            }
            Pattern::Struct { .. } | Pattern::Enum { .. } => false,
        })
    }
}

fn as_bool(v: &Value) -> Result<bool> {
    match v {
        Value::Bool(b) => Ok(*b),
        other => Err(CompilerError::internal_error(format!(
            "expected a boolean condition, got {}",
            type_name(other)
        ))),
    }
}

fn type_name(v: &Value) -> &'static str {
    match v {
        Value::Int(_) => "INT",
        Value::Float(_) => "FLOAT",
        Value::Bool(_) => "BOOL",
        Value::Str(_) => "STRING",
        Value::Char(_) => "CHAR",
        Value::Null => "NULL",
        Value::List(_) => "LIST",
        Value::Tagged(_, _) => "TAGGED",
        Value::Struct(_, _) => "STRUCT",
    }
}

/// Evaluate a builtin. Returns `Ok(None)` if `name` is not a builtin.
fn eval_builtin(name: &str, args: &[Value]) -> Result<Option<Value>> {
    let arith = |f: fn(i64, i64) -> i64, g: fn(f64, f64) -> f64| -> Result<Value> {
        bin_numeric(name, args, f, g)
    };

    let v = match name {
        "ADD" => {
            // ADD doubles as string concatenation when either side is a string.
            if args.len() == 2 && matches!((&args[0], &args[1]), (Value::Str(_), _) | (_, Value::Str(_))) {
                Value::Str(format!("{}{}", args[0], args[1]))
            } else {
                arith(|a, b| a + b, |a, b| a + b)?
            }
        }
        "SUB" => arith(|a, b| a - b, |a, b| a - b)?,
        "MUL" => arith(|a, b| a * b, |a, b| a * b)?,
        "DIV" => {
            check_arity(name, args, 2)?;
            match (&args[0], &args[1]) {
                (Value::Int(_), Value::Int(0)) => {
                    return Err(CompilerError::internal_error("division by zero".to_string()))
                }
                _ => arith(|a, b| a / b, |a, b| a / b)?,
            }
        }
        "MOD" => arith(|a, b| a % b, |a, b| a % b)?,
        "POW" => {
            check_arity(name, args, 2)?;
            match (&args[0], &args[1]) {
                (Value::Int(a), Value::Int(b)) if *b >= 0 => Value::Int(a.pow(*b as u32)),
                _ => Value::Float(to_f64(&args[0])?.powf(to_f64(&args[1])?)),
            }
        }
        "NEG" => {
            check_arity(name, args, 1)?;
            match &args[0] {
                Value::Int(a) => Value::Int(-a),
                Value::Float(a) => Value::Float(-a),
                other => return Err(type_err("NEG", other)),
            }
        }
        "EQ" => cmp_eq(args, true)?,
        "NEQ" => cmp_eq(args, false)?,
        "LT" => bin_compare(name, args, |o| o.is_lt())?,
        "LTE" => bin_compare(name, args, |o| o.is_le())?,
        "GT" => bin_compare(name, args, |o| o.is_gt())?,
        "GTE" => bin_compare(name, args, |o| o.is_ge())?,
        "AND" => {
            check_arity(name, args, 2)?;
            Value::Bool(as_bool(&args[0])? && as_bool(&args[1])?)
        }
        "OR" => {
            check_arity(name, args, 2)?;
            Value::Bool(as_bool(&args[0])? || as_bool(&args[1])?)
        }
        "NOT" => {
            check_arity(name, args, 1)?;
            Value::Bool(!as_bool(&args[0])?)
        }
        "STR" => {
            check_arity(name, args, 1)?;
            Value::Str(args[0].to_string())
        }
        "PRINT" => {
            let line: Vec<String> = args.iter().map(|a| a.to_string()).collect();
            println!("{}", line.join(" "));
            Value::Null
        }
        "LEN" => {
            check_arity(name, args, 1)?;
            match &args[0] {
                Value::List(items) => Value::Int(items.len() as i64),
                Value::Str(s) => Value::Int(s.chars().count() as i64),
                other => return Err(type_err("LEN", other)),
            }
        }
        // Optional / Result constructors.
        "SOME" | "OK" | "ERR" => Value::Tagged(name.to_string(), args.to_vec()),
        "NONE" => Value::Tagged("NONE".to_string(), Vec::new()),
        _ => return Ok(None),
    };
    Ok(Some(v))
}

fn check_arity(name: &str, args: &[Value], n: usize) -> Result<()> {
    if args.len() != n {
        Err(CompilerError::internal_error(format!(
            "{} expects {} argument(s), got {}",
            name,
            n,
            args.len()
        )))
    } else {
        Ok(())
    }
}

fn type_err(op: &str, v: &Value) -> CompilerError {
    CompilerError::internal_error(format!("{} cannot be applied to {}", op, type_name(v)))
}

fn to_f64(v: &Value) -> Result<f64> {
    match v {
        Value::Int(n) => Ok(*n as f64),
        Value::Float(x) => Ok(*x),
        other => Err(type_err("numeric operation", other)),
    }
}

fn bin_numeric(
    name: &str,
    args: &[Value],
    fi: fn(i64, i64) -> i64,
    ff: fn(f64, f64) -> f64,
) -> Result<Value> {
    check_arity(name, args, 2)?;
    match (&args[0], &args[1]) {
        (Value::Int(a), Value::Int(b)) => Ok(Value::Int(fi(*a, *b))),
        _ => Ok(Value::Float(ff(to_f64(&args[0])?, to_f64(&args[1])?))),
    }
}

fn cmp_eq(args: &[Value], want_equal: bool) -> Result<Value> {
    check_arity("EQ", args, 2)?;
    Ok(Value::Bool((args[0] == args[1]) == want_equal))
}

fn bin_compare(
    name: &str,
    args: &[Value],
    pred: fn(std::cmp::Ordering) -> bool,
) -> Result<Value> {
    check_arity(name, args, 2)?;
    let ord = match (&args[0], &args[1]) {
        (Value::Int(a), Value::Int(b)) => a.cmp(b),
        (Value::Str(a), Value::Str(b)) => a.cmp(b),
        (Value::Char(a), Value::Char(b)) => a.cmp(b),
        _ => to_f64(&args[0])?
            .partial_cmp(&to_f64(&args[1])?)
            .ok_or_else(|| CompilerError::internal_error("cannot compare NaN".to_string()))?,
    };
    Ok(Value::Bool(pred(ord)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;
    use crate::parser::parse;

    fn run(src: &str, entry: &str, args: Vec<Value>) -> Value {
        let tokens = lex(src, "t.kiru").unwrap();
        let program = parse(tokens, "t.kiru").unwrap();
        let interp = Interpreter::new(&program);
        interp.run(entry, args).unwrap()
    }

    #[test]
    fn add_function() {
        let src = r#"
            DEF add {
              INPUT: (a:INT, b:INT) OUTPUT: INT SIDE_EFFECTS: []
              STEPS: [ RETURN ADD(a, b) ]
            }
        "#;
        assert_eq!(run(src, "add", vec![Value::Int(2), Value::Int(3)]), Value::Int(5));
    }

    #[test]
    fn recursive_factorial() {
        let src = r#"
            DEF fact {
              INPUT: (n:INT) OUTPUT: INT SIDE_EFFECTS: []
              STEPS: [
                RETURN IF(LTE(n, 1), THEN: 1, ELSE: MUL(n, fact(SUB(n, 1))))
              ]
            }
        "#;
        assert_eq!(run(src, "fact", vec![Value::Int(5)]), Value::Int(120));
    }

    #[test]
    fn set_and_conditionals() {
        let src = r#"
            DEF classify {
              INPUT: (x:INT) OUTPUT: STRING SIDE_EFFECTS: []
              STEPS: [
                SET(doubled = MUL(x, 2))
                RETURN IF(GT(doubled, 10), THEN: "big", ELSE: "small")
              ]
            }
        "#;
        assert_eq!(run(src, "classify", vec![Value::Int(7)]), Value::Str("big".to_string()));
        assert_eq!(run(src, "classify", vec![Value::Int(2)]), Value::Str("small".to_string()));
    }

    #[test]
    fn string_concat_and_len() {
        let src = r#"
            DEF greet {
              INPUT: (name:STRING) OUTPUT: STRING SIDE_EFFECTS: []
              STEPS: [ RETURN ADD("hi ", name) ]
            }
        "#;
        assert_eq!(run(src, "greet", vec![Value::Str("kiru".into())]), Value::Str("hi kiru".into()));
    }

    #[test]
    fn match_expression() {
        let src = r#"
            DEF sign {
              INPUT: (n:INT) OUTPUT: STRING SIDE_EFFECTS: []
              STEPS: [
                RETURN MATCH(n, [
                  CASE(0): "zero",
                  DEFAULT: "nonzero"
                ])
              ]
            }
        "#;
        assert_eq!(run(src, "sign", vec![Value::Int(0)]), Value::Str("zero".into()));
        assert_eq!(run(src, "sign", vec![Value::Int(4)]), Value::Str("nonzero".into()));
    }
}
