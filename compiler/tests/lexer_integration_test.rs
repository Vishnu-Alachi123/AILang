//! Integration tests for the lexer

use kiru_compiler::lexer::{lex, TokenKind};

#[test]
fn test_lex_simple_function() {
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
    
    // Verify we got tokens
    assert!(tokens.len() > 10);
    
    // Check first few tokens
    assert_eq!(tokens[0].kind, TokenKind::Def);
    assert_eq!(tokens[1].kind, TokenKind::Identifier);
    assert_eq!(tokens[1].lexeme, "add");
    assert_eq!(tokens[2].kind, TokenKind::LeftBrace);
}

#[test]
fn test_lex_all_keywords() {
    let keywords = vec![
        ("DEF", TokenKind::Def),
        ("INPUT", TokenKind::Input),
        ("OUTPUT", TokenKind::Output),
        ("SIDE_EFFECTS", TokenKind::SideEffects),
        ("STEPS", TokenKind::Steps),
        ("RETURN", TokenKind::Return),
        ("SET", TokenKind::Set),
        ("SET_MUT", TokenKind::SetMut),
        ("UPDATE", TokenKind::Update),
        ("IF", TokenKind::If),
        ("THEN", TokenKind::Then),
        ("ELSE", TokenKind::Else),
        ("MATCH", TokenKind::Match),
        ("CASE", TokenKind::Case),
        ("DEFAULT", TokenKind::Default),
        ("REPEAT", TokenKind::Repeat),
        ("WHILE", TokenKind::While),
        ("FOR_EACH", TokenKind::ForEach),
        ("IN", TokenKind::In),
        ("BODY", TokenKind::Body),
        ("TRY", TokenKind::Try),
        ("ON_ERROR", TokenKind::OnError),
        ("VALIDATE", TokenKind::Validate),
        ("STRUCT", TokenKind::Struct),
        ("ENUM", TokenKind::Enum),
        ("MODULE", TokenKind::Module),
        ("IMPORT", TokenKind::Import),
        ("EXPORT", TokenKind::Export),
        ("VERIFY", TokenKind::Verify),
    ];
    
    for (keyword, expected_kind) in keywords {
        let tokens = lex(keyword, "test.kiru").unwrap();
        assert_eq!(tokens[0].kind, expected_kind, "Failed for keyword: {}", keyword);
    }
}

#[test]
fn test_lex_all_types() {
    let types = vec![
        ("INT", TokenKind::Int),
        ("FLOAT", TokenKind::Float),
        ("BOOL", TokenKind::Bool),
        ("CHAR", TokenKind::Char),
        ("STRING", TokenKind::String),
        ("BYTE", TokenKind::Byte),
        ("NULL", TokenKind::Null),
        ("UUID", TokenKind::Uuid),
        ("LIST", TokenKind::List),
        ("MAP", TokenKind::Map),
        ("HASHSET", TokenKind::SetType),
        ("TUPLE", TokenKind::Tuple),
        ("OPTIONAL", TokenKind::Optional),
        ("RESULT", TokenKind::Result),
    ];
    
    for (type_name, expected_kind) in types {
        let tokens = lex(type_name, "test.kiru").unwrap();
        assert_eq!(tokens[0].kind, expected_kind, "Failed for type: {}", type_name);
    }
}

#[test]
fn test_lex_operators() {
    let operators = vec![
        ("ADD", TokenKind::Add),
        ("SUB", TokenKind::Sub),
        ("MUL", TokenKind::Mul),
        ("DIV", TokenKind::Div),
        ("MOD", TokenKind::Mod),
        ("POW", TokenKind::Pow),
        ("NEG", TokenKind::Neg),
        ("EQ", TokenKind::Eq),
        ("NEQ", TokenKind::Neq),
        ("LT", TokenKind::Lt),
        ("LTE", TokenKind::Lte),
        ("GT", TokenKind::Gt),
        ("GTE", TokenKind::Gte),
        ("AND", TokenKind::And),
        ("OR", TokenKind::Or),
        ("NOT", TokenKind::Not),
    ];
    
    for (op, expected_kind) in operators {
        let tokens = lex(op, "test.kiru").unwrap();
        assert_eq!(tokens[0].kind, expected_kind, "Failed for operator: {}", op);
    }
}

#[test]
fn test_lex_example_from_spec() {
    let source = r#"
        DEF add_user {
          INPUT: (name:STRING, age:INT[0-150])
          OUTPUT: RESULT[UUID, ERROR]
          SIDE_EFFECTS: [DB.WRITE]
          STEPS: [
            VALIDATE(GT(age, 0), ON_FAIL: RETURN ERROR("invalid_age")),
            SET(user_id = UUID.GENERATE()),
            DB.INSERT(table=users, data={name, age, user_id}),
            RETURN RESULT.OK(user_id)
          ]
        }
    "#;
    
    let result = lex(source, "test.kiru");
    assert!(result.is_ok(), "Failed to lex example from spec: {:?}", result.err());
    
    let tokens = result.unwrap();
    assert!(tokens.len() > 50, "Expected many tokens, got {}", tokens.len());
}
