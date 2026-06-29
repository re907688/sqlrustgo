use crate::parser::lexer::Lexer;
use crate::parser::token::Token;
use crate::Result;
use crate::SqlError;

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Select(SelectStmt),
    Insert(InsertStmt),
    Update(UpdateStmt),
    Delete(DeleteStmt),
    CreateTable(CreateTableStmt),
}

#[derive(Debug, Clone, PartialEq)]
pub struct SelectStmt {
    pub columns: Vec<ColumnExpr>,
    pub from: String,
    pub where_clause: Option<Condition>,
    pub order_by: Option<Vec<OrderExpr>>,
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InsertStmt {
    pub table: String,
    pub columns: Vec<String>,
    pub values: Vec<Vec<ValueExpr>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UpdateStmt {
    pub table: String,
    pub sets: Vec<SetExpr>,
    pub where_clause: Option<Condition>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeleteStmt {
    pub table: String,
    pub where_clause: Option<Condition>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CreateTableStmt {
    pub name: String,
    pub columns: Vec<ColumnDef>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnDef {
    pub name: String,
    pub data_type: DataType,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DataType {
    Integer,
    Float,
    Text,
    Boolean,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnExpr {
    pub name: String,
    pub alias: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ValueExpr {
    Number(f64),
    String(String),
    Boolean(bool),
    Null,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SetExpr {
    pub column: String,
    pub value: ValueExpr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OrderExpr {
    pub column: String,
    pub desc: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Condition {
    Equal(String, ValueExpr),
    NotEqual(String, ValueExpr),
    Less(String, ValueExpr),
    Greater(String, ValueExpr),
    LessEqual(String, ValueExpr),
    GreaterEqual(String, ValueExpr),
    And(Box<Condition>, Box<Condition>),
    Or(Box<Condition>, Box<Condition>),
}

pub struct Parser {
    lexer: Lexer,
    current_token: Token,
}

impl Parser {
    pub fn new(input: &str) -> Self {
        let mut lexer = Lexer::new(input);
        let current_token = lexer.next_token();
        Parser {
            lexer,
            current_token,
        }
    }

    pub fn parse(&mut self) -> Result<Statement> {
        match &self.current_token {
            Token::Select => self.parse_select(),
            Token::Insert => self.parse_insert(),
            Token::Update => self.parse_update(),
            Token::Delete => self.parse_delete(),
            Token::Create => self.parse_create(),
            _ => Err(SqlError::ParseError(format!(
                "Unexpected token: {}",
                self.current_token
            ))),
        }
    }

    fn advance(&mut self) {
        self.current_token = self.lexer.next_token();
    }

    fn expect(&mut self, token: Token) -> Result<()> {
        if self.current_token == token {
            self.advance();
            Ok(())
        } else {
            Err(SqlError::ParseError(format!(
                "Expected {:?}, got {:?}",
                token, self.current_token
            )))
        }
    }

    fn parse_select(&mut self) -> Result<Statement> {
        self.advance(); // SELECT

        let mut columns = Vec::new();
        if self.current_token == Token::Star {
            columns.push(ColumnExpr {
                name: "*".to_string(),
                alias: None,
            });
            self.advance();
        } else {
            columns.push(self.parse_column_expr()?);
            while self.current_token == Token::Comma {
                self.advance();
                columns.push(self.parse_column_expr()?);
            }
        }

        self.expect(Token::From)?;
        let table = self.parse_identifier()?;

        let mut where_clause = None;
        if self.current_token == Token::Where {
            self.advance();
            where_clause = Some(self.parse_condition()?);
        }

        let mut order_by = None;
        if self.current_token == Token::Order {
            self.advance();
            self.expect(Token::By)?;
            let mut orders = Vec::new();
            orders.push(self.parse_order_expr()?);
            while self.current_token == Token::Comma {
                self.advance();
                orders.push(self.parse_order_expr()?);
            }
            order_by = Some(orders);
        }

        let mut limit = None;
        if self.current_token == Token::Limit {
            self.advance();
            if let Token::Number(n) = self.current_token {
                limit = Some(n as usize);
                self.advance();
            }
        }

        Ok(Statement::Select(SelectStmt {
            columns,
            from: table,
            where_clause,
            order_by,
            limit,
        }))
    }

    fn parse_insert(&mut self) -> Result<Statement> {
        self.advance(); // INSERT
        self.expect(Token::Into)?;
        let table = self.parse_identifier()?;
        self.expect(Token::LeftParen)?;
        let mut columns = Vec::new();
        columns.push(self.parse_identifier()?);
        while self.current_token == Token::Comma {
            self.advance();
            columns.push(self.parse_identifier()?);
        }
        self.expect(Token::RightParen)?;
        self.expect(Token::Values)?;
        self.expect(Token::LeftParen)?;
        let mut values = Vec::new();
        values.push(self.parse_value_list()?);
        while self.current_token == Token::Comma {
            self.advance();
            values.push(self.parse_value_list()?);
        }
        self.expect(Token::RightParen)?;

        Ok(Statement::Insert(InsertStmt {
            table,
            columns,
            values,
        }))
    }

    fn parse_update(&mut self) -> Result<Statement> {
        self.advance(); // UPDATE
        let table = self.parse_identifier()?;
        self.expect(Token::Set)?;
        let mut sets = Vec::new();
        sets.push(self.parse_set_expr()?);
        while self.current_token == Token::Comma {
            self.advance();
            sets.push(self.parse_set_expr()?);
        }
        let mut where_clause = None;
        if self.current_token == Token::Where {
            self.advance();
            where_clause = Some(self.parse_condition()?);
        }
        Ok(Statement::Update(UpdateStmt {
            table,
            sets,
            where_clause,
        }))
    }

    fn parse_delete(&mut self) -> Result<Statement> {
        self.advance(); // DELETE
        self.expect(Token::From)?;
        let table = self.parse_identifier()?;
        let mut where_clause = None;
        if self.current_token == Token::Where {
            self.advance();
            where_clause = Some(self.parse_condition()?);
        }
        Ok(Statement::Delete(DeleteStmt {
            table,
            where_clause,
        }))
    }

    fn parse_create(&mut self) -> Result<Statement> {
        self.advance(); // CREATE
        self.expect(Token::Table)?;
        let name = self.parse_identifier()?;
        self.expect(Token::LeftParen)?;
        let mut columns = Vec::new();
        columns.push(self.parse_column_def()?);
        while self.current_token == Token::Comma {
            self.advance();
            columns.push(self.parse_column_def()?);
        }
        self.expect(Token::RightParen)?;
        Ok(Statement::CreateTable(CreateTableStmt { name, columns }))
    }

    fn parse_column_expr(&mut self) -> Result<ColumnExpr> {
        let name = self.parse_identifier()?;
        let alias = if self.current_token == Token::As {
            self.advance();
            Some(self.parse_identifier()?)
        } else {
            None
        };
        Ok(ColumnExpr { name, alias })
    }

    fn parse_order_expr(&mut self) -> Result<OrderExpr> {
        let column = self.parse_identifier()?;
        let mut desc = false;
        if self.current_token == Token::Desc {
            desc = true;
            self.advance();
        } else if self.current_token == Token::Asc {
            self.advance();
        }
        Ok(OrderExpr { column, desc })
    }

    fn parse_condition(&mut self) -> Result<Condition> {
        let mut left = self.parse_simple_condition()?;
        while self.current_token == Token::And || self.current_token == Token::Or {
            let op = self.current_token.clone();
            self.advance();
            let right = self.parse_simple_condition()?;
            left = match op {
                Token::And => Condition::And(Box::new(left), Box::new(right)),
                Token::Or => Condition::Or(Box::new(left), Box::new(right)),
                _ => unreachable!(),
            };
        }
        Ok(left)
    }

    fn parse_simple_condition(&mut self) -> Result<Condition> {
        let col = self.parse_identifier()?;
        match &self.current_token {
            Token::Equal => {
                self.advance();
                Ok(Condition::Equal(col, self.parse_value()?))
            }
            Token::NotEqual => {
                self.advance();
                Ok(Condition::NotEqual(col, self.parse_value()?))
            }
            Token::Less => {
                self.advance();
                Ok(Condition::Less(col, self.parse_value()?))
            }
            Token::Greater => {
                self.advance();
                Ok(Condition::Greater(col, self.parse_value()?))
            }
            Token::LessEqual => {
                self.advance();
                Ok(Condition::LessEqual(col, self.parse_value()?))
            }
            Token::GreaterEqual => {
                self.advance();
                Ok(Condition::GreaterEqual(col, self.parse_value()?))
            }
            _ => Err(SqlError::ParseError(format!(
                "Expected comparison operator, got {}",
                self.current_token
            ))),
        }
    }

    fn parse_set_expr(&mut self) -> Result<SetExpr> {
        let column = self.parse_identifier()?;
        self.expect(Token::Equal)?;
        let value = self.parse_value()?;
        Ok(SetExpr { column, value })
    }

    fn parse_value_list(&mut self) -> Result<Vec<ValueExpr>> {
        let mut values = Vec::new();
        values.push(self.parse_value()?);
        while self.current_token == Token::Comma {
            self.advance();
            values.push(self.parse_value()?);
        }
        Ok(values)
    }

    fn parse_value(&mut self) -> Result<ValueExpr> {
        match &self.current_token {
            Token::Number(n) => {
                let v = ValueExpr::Number(*n);
                self.advance();
                Ok(v)
            }
            Token::String(s) => {
                let v = ValueExpr::String(s.clone());
                self.advance();
                Ok(v)
            }
            Token::Identifier(s) if s.to_uppercase() == "TRUE" => {
                self.advance();
                Ok(ValueExpr::Boolean(true))
            }
            Token::Identifier(s) if s.to_uppercase() == "FALSE" => {
                self.advance();
                Ok(ValueExpr::Boolean(false))
            }
            Token::Identifier(s) if s.to_uppercase() == "NULL" => {
                self.advance();
                Ok(ValueExpr::Null)
            }
            _ => Err(SqlError::ParseError(format!(
                "Expected value, got {}",
                self.current_token
            ))),
        }
    }

    fn parse_column_def(&mut self) -> Result<ColumnDef> {
        let name = self.parse_identifier()?;
        let data_type = match &self.current_token {
            Token::Identifier(s) if s.to_uppercase() == "INT" || s.to_uppercase() == "INTEGER" => {
                self.advance();
                DataType::Integer
            }
            Token::Identifier(s) if s.to_uppercase() == "FLOAT" || s.to_uppercase() == "REAL" => {
                self.advance();
                DataType::Float
            }
            Token::Identifier(s)
                if s.to_uppercase() == "TEXT"
                    || s.to_uppercase() == "VARCHAR"
                    || s.to_uppercase() == "STRING" =>
            {
                self.advance();
                DataType::Text
            }
            Token::Identifier(s) if s.to_uppercase() == "BOOL" || s.to_uppercase() == "BOOLEAN" => {
                self.advance();
                DataType::Boolean
            }
            _ => DataType::Text,
        };
        Ok(ColumnDef { name, data_type })
    }

    fn parse_identifier(&mut self) -> Result<String> {
        match &self.current_token {
            Token::Identifier(s) => {
                let name = s.clone();
                self.advance();
                Ok(name)
            }
            _ => Err(SqlError::ParseError(format!(
                "Expected identifier, got {}",
                self.current_token
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_select() {
        let mut parser = Parser::new("SELECT id, name FROM users WHERE id = 1");
        let stmt = parser.parse().unwrap();
        match stmt {
            Statement::Select(s) => {
                assert_eq!(s.columns.len(), 2);
                assert_eq!(s.from, "users");
                assert!(s.where_clause.is_some());
            }
            _ => panic!("Expected SELECT statement"),
        }
    }

    #[test]
    fn test_parse_insert() {
        let mut parser = Parser::new("INSERT INTO users (id, name) VALUES (1, 'Alice')");
        let stmt = parser.parse().unwrap();
        match stmt {
            Statement::Insert(i) => {
                assert_eq!(i.table, "users");
                assert_eq!(i.columns.len(), 2);
                assert_eq!(i.values.len(), 1);
            }
            _ => panic!("Expected INSERT statement"),
        }
    }

    #[test]
    fn test_parse_delete() {
        let mut parser = Parser::new("DELETE FROM users WHERE id = 5");
        let stmt = parser.parse().unwrap();
        match stmt {
            Statement::Delete(d) => {
                assert_eq!(d.table, "users");
                assert!(d.where_clause.is_some());
            }
            _ => panic!("Expected DELETE statement"),
        }
    }
}
