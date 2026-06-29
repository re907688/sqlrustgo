use crate::parser::token::Token;

pub struct Lexer {
    input: Vec<char>,
    position: usize,
    read_position: usize,
    ch: char,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        let mut l = Lexer {
            input: input.chars().collect(),
            position: 0,
            read_position: 0,
            ch: '\0',
        };
        l.read_char();
        l
    }

    fn read_char(&mut self) {
        if self.read_position >= self.input.len() {
            self.ch = '\0';
        } else {
            self.ch = self.input[self.read_position];
        }
        self.position = self.read_position;
        self.read_position += 1;
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();
        self.skip_comment();
        self.skip_whitespace();

        let tok = match self.ch {
            '\0' => Token::EOF,
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Star,
            '/' => Token::Slash,
            '=' => Token::Equal,
            '!' => {
                if self.peek_char() == '=' {
                    self.read_char();
                    Token::NotEqual
                } else {
                    Token::Not
                }
            }
            '<' => {
                if self.peek_char() == '=' {
                    self.read_char();
                    Token::LessEqual
                } else {
                    Token::Less
                }
            }
            '>' => {
                if self.peek_char() == '=' {
                    self.read_char();
                    Token::GreaterEqual
                } else {
                    Token::Greater
                }
            }
            ',' => Token::Comma,
            ';' => Token::Semicolon,
            '(' => Token::LeftParen,
            ')' => Token::RightParen,
            '\'' => self.read_string(),
            '"' => self.read_quoted_identifier(),
            _ => {
                if self.ch.is_ascii_digit() || (self.ch == '.' && self.peek_char().is_ascii_digit())
                {
                    return self.read_number();
                }
                if self.ch.is_ascii_alphabetic() || self.ch == '_' {
                    return self.read_identifier();
                }
                Token::EOF
            }
        };

        self.read_char();
        tok
    }

    fn peek_char(&self) -> char {
        if self.read_position >= self.input.len() {
            '\0'
        } else {
            self.input[self.read_position]
        }
    }

    fn skip_whitespace(&mut self) {
        while self.ch.is_ascii_whitespace() {
            self.read_char();
        }
    }

    fn skip_comment(&mut self) {
        if self.ch == '-' && self.peek_char() == '-' {
            while self.ch != '\n' && self.ch != '\0' {
                self.read_char();
            }
        }
    }

    fn read_identifier(&mut self) -> Token {
        let pos = self.position;
        while self.ch.is_ascii_alphanumeric() || self.ch == '_' {
            self.read_char();
        }
        let ident: String = self.input[pos..self.position].iter().collect();
        Token::is_keyword(&ident).unwrap_or(Token::Identifier(ident))
    }

    fn read_number(&mut self) -> Token {
        let pos = self.position;
        let mut has_dot = false;
        while self.ch.is_ascii_digit() || (self.ch == '.' && !has_dot) {
            if self.ch == '.' {
                has_dot = true;
            }
            self.read_char();
        }
        let num_str: String = self.input[pos..self.position].iter().collect();
        match num_str.parse::<f64>() {
            Ok(n) => Token::Number(n),
            Err(_) => Token::Identifier(num_str),
        }
    }

    fn read_string(&mut self) -> Token {
        self.read_char();
        let pos = self.position;
        while self.ch != '\'' && self.ch != '\0' {
            self.read_char();
        }
        let s: String = self.input[pos..self.position].iter().collect();
        Token::String(s)
    }

    fn read_quoted_identifier(&mut self) -> Token {
        self.read_char();
        let pos = self.position;
        while self.ch != '"' && self.ch != '\0' {
            self.read_char();
        }
        let s: String = self.input[pos..self.position].iter().collect();
        Token::Identifier(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lexer_select() {
        let mut lexer = Lexer::new("SELECT * FROM users");
        assert_eq!(lexer.next_token(), Token::Select);
        assert_eq!(lexer.next_token(), Token::Star);
        assert_eq!(lexer.next_token(), Token::From);
        assert_eq!(lexer.next_token(), Token::Identifier("users".to_string()));
        assert_eq!(lexer.next_token(), Token::EOF);
    }

    #[test]
    fn test_lexer_insert() {
        let mut lexer = Lexer::new("INSERT INTO users (id, name) VALUES (1, 'Alice')");
        assert_eq!(lexer.next_token(), Token::Insert);
        assert_eq!(lexer.next_token(), Token::Into);
        assert_eq!(lexer.next_token(), Token::Identifier("users".to_string()));
        assert_eq!(lexer.next_token(), Token::LeftParen);
        assert_eq!(lexer.next_token(), Token::Identifier("id".to_string()));
        assert_eq!(lexer.next_token(), Token::Comma);
        assert_eq!(lexer.next_token(), Token::Identifier("name".to_string()));
        assert_eq!(lexer.next_token(), Token::RightParen);
        assert_eq!(lexer.next_token(), Token::Values);
        assert_eq!(lexer.next_token(), Token::LeftParen);
        assert_eq!(lexer.next_token(), Token::Number(1.0));
        assert_eq!(lexer.next_token(), Token::Comma);
        assert_eq!(lexer.next_token(), Token::String("Alice".to_string()));
        assert_eq!(lexer.next_token(), Token::RightParen);
        assert_eq!(lexer.next_token(), Token::EOF);
    }

    #[test]
    fn test_lexer_operators() {
        let mut lexer = Lexer::new("a >= 5 AND b < 10");
        assert_eq!(lexer.next_token(), Token::Identifier("a".to_string()));
        assert_eq!(lexer.next_token(), Token::GreaterEqual);
        assert_eq!(lexer.next_token(), Token::Number(5.0));
        assert_eq!(lexer.next_token(), Token::And);
        assert_eq!(lexer.next_token(), Token::Identifier("b".to_string()));
        assert_eq!(lexer.next_token(), Token::Less);
        assert_eq!(lexer.next_token(), Token::Number(10.0));
        assert_eq!(lexer.next_token(), Token::EOF);
    }
}
