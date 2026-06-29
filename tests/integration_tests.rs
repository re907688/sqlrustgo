use sqlrustgo::parser::lexer::Lexer;
use sqlrustgo::parser::parser::{Parser, Statement};
use sqlrustgo::parser::token::Token;
use sqlrustgo::storage::StorageEngine;
use sqlrustgo::types::{Column, DataType, Row, Schema, Value};

#[test]
fn test_full_sql_workflow() {
    let mut storage = StorageEngine::new("test_data_integration");

    // CREATE TABLE
    let schema = Schema::new(vec![
        Column {
            name: "id".to_string(),
            data_type: DataType::Integer,
        },
        Column {
            name: "name".to_string(),
            data_type: DataType::Text,
        },
        Column {
            name: "age".to_string(),
            data_type: DataType::Integer,
        },
    ]);
    storage.create_table("users", schema).unwrap();

    // INSERT
    for i in 1..=5 {
        let name = format!("User{}", i);
        let age = 20 + i;
        storage
            .insert_row(
                "users",
                Row::new(vec![
                    Value::Integer(i as i64),
                    Value::Text(name),
                    Value::Integer(age as i64),
                ]),
            )
            .unwrap();
    }

    // SCAN
    let rows = storage.scan_table("users").unwrap();
    assert_eq!(rows.len(), 5);

    // Test parser
    let mut parser = Parser::new("SELECT id, name FROM users WHERE id = 1");
    let stmt = parser.parse().unwrap();
    match stmt {
        Statement::Select(s) => {
            assert_eq!(s.columns.len(), 2);
            assert_eq!(s.from, "users");
        }
        _ => panic!("Expected SELECT"),
    }

    // Cleanup
    let _ = std::fs::remove_dir_all("test_data_integration");
}

#[test]
fn test_lexer_tokens() {
    let mut lexer = Lexer::new("SELECT id, name FROM users WHERE age >= 18 AND name = 'Alice'");

    assert_eq!(lexer.next_token(), Token::Select);
    assert_eq!(lexer.next_token(), Token::Identifier("id".to_string()));
    assert_eq!(lexer.next_token(), Token::Comma);
    assert_eq!(lexer.next_token(), Token::Identifier("name".to_string()));
    assert_eq!(lexer.next_token(), Token::From);
    assert_eq!(lexer.next_token(), Token::Identifier("users".to_string()));
    assert_eq!(lexer.next_token(), Token::Where);
    assert_eq!(lexer.next_token(), Token::Identifier("age".to_string()));
    assert_eq!(lexer.next_token(), Token::GreaterEqual);
    assert_eq!(lexer.next_token(), Token::Number(18.0));
    assert_eq!(lexer.next_token(), Token::And);
    assert_eq!(lexer.next_token(), Token::Identifier("name".to_string()));
    assert_eq!(lexer.next_token(), Token::Equal);
    assert_eq!(lexer.next_token(), Token::String("Alice".to_string()));
    assert_eq!(lexer.next_token(), Token::EOF);
}
