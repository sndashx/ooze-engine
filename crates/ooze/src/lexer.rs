use crate::token::{Span, Token, TokenType};

#[derive(Debug)]
pub struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            chars: input.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    fn current(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.current();
        if ch.is_some() {
            self.pos += 1;
            if ch == Some('\n') {
                self.line += 1;
                self.col = 1;
            } else {
                self.col += 1;
            }
        }
        ch
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos + 1).copied()
    }

    fn span(&self) -> Span {
        Span::new(self.line, self.col, self.pos)
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current() {
            if ch == ' ' || ch == '\t' || ch == '\r' {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn lex_string(&mut self) -> Token {
        let start = self.span();
        self.advance();
        let mut s = String::new();
        loop {
            match self.advance() {
                None | Some('"') => break,
                Some(c) => s.push(c),
            }
        }
        Token::new(TokenType::String(s), start)
    }

    fn lex_number(&mut self, first: char) -> Token {
        let start = self.span();
        let mut s = String::new();
        s.push(first);
        self.advance(); // consume the first character
        while let Some(ch) = self.current() {
            if ch.is_ascii_digit() || ch == '.' {
                s.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        let n: f64 = s.parse().unwrap_or(0.0);
        Token::new(TokenType::Number(n), start)
    }

    fn lex_ident(&mut self, first: char) -> Token {
        let start = self.span();
        let mut s = String::new();
        s.push(first);
        self.advance(); // consume the first character
        while let Some(ch) = self.current() {
            if ch.is_alphanumeric() || ch == '_' || ch == '-' {
                s.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        Token::new(TokenType::Ident(s), start)
    }

    fn lex_comment(&mut self) -> Token {
        let start = self.span();
        while let Some(ch) = self.advance() {
            if ch == '\n' {
                break;
            }
        }
        Token::new(TokenType::Hash, start)
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();
        let start = self.span();
        match self.current() {
            None => Token::new(TokenType::Eof, start),
            Some('\n') => {
                self.advance();
                Token::new(TokenType::Newline, start)
            }
            Some('[') => {
                self.advance();
                Token::new(TokenType::OpenBracket, start)
            }
            Some(']') => {
                self.advance();
                Token::new(TokenType::CloseBracket, start)
            }
            Some(':') => {
                self.advance();
                Token::new(TokenType::Colon, start)
            }
            Some(',') => {
                self.advance();
                Token::new(TokenType::Comma, start)
            }
            Some('.') => {
                self.advance();
                Token::new(TokenType::Dot, start)
            }
            Some('"') => self.lex_string(),
            Some('#') => self.lex_comment(),
            Some(c)
                if c.is_ascii_digit()
                    || c == '-' && self.peek().is_some_and(|p| p.is_ascii_digit()) =>
            {
                self.lex_number(c)
            }
            Some(c) if c.is_alphabetic() || c == '_' => self.lex_ident(c),
            Some(c) => {
                self.advance();
                let mut s = String::new();
                s.push(c);
                Token::new(TokenType::Ident(s), start)
            }
        }
    }
}

impl Iterator for Lexer {
    type Item = Token;
    fn next(&mut self) -> Option<Self::Item> {
        let token = self.next_token();
        if token.token_type == TokenType::Eof {
            None
        } else {
            Some(token)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_tokens() {
        let input = "[TAG: value]";
        let mut lex = Lexer::new(input);
        assert_eq!(lex.next_token().token_type, TokenType::OpenBracket);
        assert_eq!(lex.next_token().token_type, TokenType::Ident("TAG".into()));
        assert_eq!(lex.next_token().token_type, TokenType::Colon);
        assert_eq!(
            lex.next_token().token_type,
            TokenType::Ident("value".into())
        );
        assert_eq!(lex.next_token().token_type, TokenType::CloseBracket);
        assert_eq!(lex.next_token().token_type, TokenType::Eof);
    }

    #[test]
    fn test_string() {
        let input = r#"[SAY: "hello world"]"#;
        let mut lex = Lexer::new(input);
        assert_eq!(lex.next_token().token_type, TokenType::OpenBracket);
        assert_eq!(lex.next_token().token_type, TokenType::Ident("SAY".into()));
        assert_eq!(lex.next_token().token_type, TokenType::Colon);
        assert_eq!(
            lex.next_token().token_type,
            TokenType::String("hello world".into())
        );
        assert_eq!(lex.next_token().token_type, TokenType::CloseBracket);
    }

    #[test]
    fn test_number() {
        let input = "[MUL: 3.14 2]";
        let mut lex = Lexer::new(input);
        assert_eq!(lex.next_token().token_type, TokenType::OpenBracket);
        assert_eq!(lex.next_token().token_type, TokenType::Ident("MUL".into()));
        assert_eq!(lex.next_token().token_type, TokenType::Colon);
        assert_eq!(lex.next_token().token_type, TokenType::Number(3.14));
        assert_eq!(lex.next_token().token_type, TokenType::Number(2.0));
        assert_eq!(lex.next_token().token_type, TokenType::CloseBracket);
    }

    #[test]
    fn test_newlines() {
        let input = "[A]\n[B]";
        let mut lex = Lexer::new(input);
        let tokens: Vec<_> = lex.collect();
        assert_eq!(tokens.len(), 7);
    }
}
