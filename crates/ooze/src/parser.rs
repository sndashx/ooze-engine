use crate::ast::{Expr, Program, Stmt, Value};
use crate::lexer::Lexer;
use crate::token::{Span, Token, TokenType};

#[derive(Debug)]
pub struct Parser {
    lexer: Lexer,
    current: Token,
    peek: Token,
}

#[derive(Debug, Clone)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Self {
        let current = lexer.next_token();
        let peek = lexer.next_token();
        Self {
            lexer,
            current,
            peek,
        }
    }

    fn advance(&mut self) {
        self.current = self.peek.clone();
        self.peek = self.lexer.next_token();
    }

    fn expect(&mut self, tt: TokenType) -> Result<(), ParseError> {
        if std::mem::discriminant(&self.current.token_type) == std::mem::discriminant(&tt) {
            self.advance();
            Ok(())
        } else {
            Err(ParseError {
                message: format!("Expected {}, got {}", tt, self.current.token_type),
                span: self.current.span,
            })
        }
    }

    fn parse_value(&mut self) -> Result<Value, ParseError> {
        let token = self.current.clone();
        match &token.token_type {
            TokenType::String(s) => {
                self.advance();
                Ok(Value::String(s.clone()))
            }
            TokenType::Number(n) => {
                self.advance();
                Ok(Value::Number(*n))
            }
            TokenType::Ident(s) => {
                self.advance();
                match s.as_str() {
                    "true" => Ok(Value::Bool(true)),
                    "false" => Ok(Value::Bool(false)),
                    "null" => Ok(Value::Null),
                    _ => Ok(Value::Ident(s.clone())),
                }
            }
            TokenType::OpenBracket => self.parse_tag_expr(),
            _ => Err(ParseError {
                message: format!("Unexpected token: {}", token.token_type),
                span: token.span,
            }),
        }
    }

    fn parse_tag_expr(&mut self) -> Result<Value, ParseError> {
        self.advance();
        let name = match &self.current.token_type {
            TokenType::Ident(s) => {
                let n = s.clone();
                self.advance();
                n
            }
            _ => {
                return Err(ParseError {
                    message: "Expected tag name after [".to_string(),
                    span: self.current.span,
                })
            }
        };

        let mut args = Vec::new();
        while self.current.token_type != TokenType::CloseBracket
            && self.current.token_type != TokenType::Eof
            && self.current.token_type != TokenType::Newline
        {
            if self.current.token_type == TokenType::Colon {
                self.advance();
            }
            args.push(self.parse_expr()?);
        }

        if self.current.token_type == TokenType::CloseBracket {
            self.advance();
        }

        Ok(Value::Ident(name))
    }

    fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        match &self.current.token_type {
            TokenType::String(s) => {
                let v = Value::String(s.clone());
                self.advance();
                Ok(Expr::Value(v))
            }
            TokenType::Number(n) => {
                let v = Value::Number(*n);
                self.advance();
                Ok(Expr::Value(v))
            }
            TokenType::Ident(s) => match s.as_str() {
                "true" => {
                    self.advance();
                    Ok(Expr::Value(Value::Bool(true)))
                }
                "false" => {
                    self.advance();
                    Ok(Expr::Value(Value::Bool(false)))
                }
                "null" => {
                    self.advance();
                    Ok(Expr::Value(Value::Null))
                }
                _ => {
                    let name = s.clone();
                    self.advance();
                    Ok(Expr::Var(name))
                }
            },
            TokenType::OpenBracket => {
                self.advance();
                let name = match &self.current.token_type {
                    TokenType::Ident(s) => {
                        let n = s.clone();
                        self.advance();
                        n
                    }
                    _ => {
                        return Err(ParseError {
                            message: "Expected tag name".to_string(),
                            span: self.current.span,
                        })
                    }
                };

                let mut args = Vec::new();
                let mut body = None;

                while self.current.token_type != TokenType::CloseBracket
                    && self.current.token_type != TokenType::Eof
                {
                    if self.current.token_type == TokenType::Colon {
                        self.advance();
                        continue;
                    }
                    if self.current.token_type == TokenType::Newline {
                        self.advance();
                        let mut stmts = Vec::new();
                        while self.current.token_type != TokenType::CloseBracket
                            && self.current.token_type != TokenType::Eof
                        {
                            if self.current.token_type == TokenType::Newline {
                                self.advance();
                                continue;
                            }
                            stmts.push(self.parse_stmt()?);
                        }
                        body = Some(stmts);
                        break;
                    }
                    args.push(self.parse_expr()?);
                }

                if self.current.token_type == TokenType::CloseBracket {
                    self.advance();
                }

                Ok(Expr::Tag { name, args, body })
            }
            TokenType::Hash => {
                self.advance();
                self.parse_expr()
            }
            _ => Err(ParseError {
                message: format!(
                    "Unexpected token in expression: {}",
                    self.current.token_type
                ),
                span: self.current.span,
            }),
        }
    }

    fn parse_stmt(&mut self) -> Result<Stmt, ParseError> {
        match &self.current.token_type {
            TokenType::OpenBracket => self.parse_tag_stmt(),
            TokenType::Ident(s) if s == "SET" => self.parse_assign(),
            _ => {
                let expr = self.parse_expr()?;
                Ok(Stmt::Expr(expr))
            }
        }
    }

    fn parse_tag_stmt(&mut self) -> Result<Stmt, ParseError> {
        self.advance();
        let name = match &self.current.token_type {
            TokenType::Ident(s) => {
                let n = s.clone();
                self.advance();
                n
            }
            _ => {
                return Err(ParseError {
                    message: "Expected tag name".to_string(),
                    span: self.current.span,
                })
            }
        };

        match name.as_str() {
            "IF" => self.parse_if(),
            "WHILE" => self.parse_while(),
            "FOR" => self.parse_for(),
            "RETURN" => self.parse_return(),
            "BREAK" => self.parse_break(),
            "CONTINUE" => self.parse_continue(),
            "ELSE" => {
                return Err(ParseError {
                    message: "ELSE without matching IF".to_string(),
                    span: self.current.span,
                });
            }
            _ => {
                let mut args = Vec::new();
                let mut body = None;

                while self.current.token_type != TokenType::CloseBracket
                    && self.current.token_type != TokenType::Eof
                {
                    if self.current.token_type == TokenType::Colon {
                        self.advance();
                        continue;
                    }
                    if self.current.token_type == TokenType::Newline {
                        self.advance();
                        let mut stmts = Vec::new();
                        while self.current.token_type != TokenType::CloseBracket
                            && self.current.token_type != TokenType::Eof
                        {
                            if self.current.token_type == TokenType::Newline {
                                self.advance();
                                continue;
                            }
                            stmts.push(self.parse_stmt()?);
                        }
                        body = Some(stmts);
                        break;
                    }
                    args.push(self.parse_expr()?);
                }

                if self.current.token_type == TokenType::CloseBracket {
                    self.advance();
                }

                Ok(Stmt::Tag { name, args, body })
            }
        }
    }

    fn parse_if(&mut self) -> Result<Stmt, ParseError> {
        let condition = Box::new(self.parse_expr()?);
        let mut then_branch = Vec::new();

        while self.current.token_type != TokenType::CloseBracket
            && self.current.token_type != TokenType::Eof
        {
            if self.current.token_type == TokenType::Newline {
                self.advance();
                continue;
            }
            if self.current.token_type == TokenType::OpenBracket {
                if let TokenType::Ident(s) = &self.peek.token_type {
                    if s == "ELSE" {
                        break;
                    }
                }
            }
            then_branch.push(self.parse_stmt()?);
        }

        let mut else_branch = None;
        if self.current.token_type == TokenType::OpenBracket
            && matches!(&self.peek.token_type, TokenType::Ident(s) if s == "ELSE")
        {
            self.advance();
            self.advance();
            let mut else_stmts = Vec::new();
            while self.current.token_type != TokenType::CloseBracket
                && self.current.token_type != TokenType::Eof
            {
                if self.current.token_type == TokenType::Newline {
                    self.advance();
                    continue;
                }
                else_stmts.push(self.parse_stmt()?);
            }
            if self.current.token_type == TokenType::CloseBracket {
                self.advance();
            }
            else_branch = Some(else_stmts);
        }

        if self.current.token_type == TokenType::CloseBracket {
            self.advance();
        }

        Ok(Stmt::If {
            condition,
            then_branch,
            else_branch,
        })
    }

    fn parse_while(&mut self) -> Result<Stmt, ParseError> {
        let condition = Box::new(self.parse_expr()?);
        let mut body = Vec::new();

        while self.current.token_type != TokenType::CloseBracket
            && self.current.token_type != TokenType::Eof
        {
            if self.current.token_type == TokenType::Newline {
                self.advance();
                continue;
            }
            body.push(self.parse_stmt()?);
        }

        if self.current.token_type == TokenType::CloseBracket {
            self.advance();
        }

        Ok(Stmt::While { condition, body })
    }

    fn parse_for(&mut self) -> Result<Stmt, ParseError> {
        let var = match &self.current.token_type {
            TokenType::Ident(s) => {
                let v = s.clone();
                self.advance();
                v
            }
            _ => {
                return Err(ParseError {
                    message: "Expected variable name in FOR".to_string(),
                    span: self.current.span,
                })
            }
        };

        let iter = Box::new(self.parse_expr()?);
        let mut body = Vec::new();

        while self.current.token_type != TokenType::CloseBracket
            && self.current.token_type != TokenType::Eof
        {
            if self.current.token_type == TokenType::Newline {
                self.advance();
                continue;
            }
            body.push(self.parse_stmt()?);
        }

        if self.current.token_type == TokenType::CloseBracket {
            self.advance();
        }

        Ok(Stmt::For { var, iter, body })
    }

    fn parse_return(&mut self) -> Result<Stmt, ParseError> {
        let expr = self.parse_expr()?;
        if self.current.token_type == TokenType::CloseBracket {
            self.advance();
        }
        Ok(Stmt::Return(Box::new(expr)))
    }

    fn parse_break(&mut self) -> Result<Stmt, ParseError> {
        if self.current.token_type == TokenType::CloseBracket {
            self.advance();
        }
        Ok(Stmt::Break)
    }

    fn parse_continue(&mut self) -> Result<Stmt, ParseError> {
        if self.current.token_type == TokenType::CloseBracket {
            self.advance();
        }
        Ok(Stmt::Continue)
    }

    fn parse_assign(&mut self) -> Result<Stmt, ParseError> {
        self.advance();
        let name = match &self.current.token_type {
            TokenType::Ident(s) => {
                let n = s.clone();
                self.advance();
                n
            }
            _ => {
                return Err(ParseError {
                    message: "Expected variable name".to_string(),
                    span: self.current.span,
                })
            }
        };
        let value = Box::new(self.parse_expr()?);
        Ok(Stmt::Assign { name, value })
    }

    pub fn parse(mut self) -> Result<Program, Vec<ParseError>> {
        let mut stmts = Vec::new();
        let mut errors = Vec::new();

        loop {
            match self.current.token_type {
                TokenType::Eof => break,
                TokenType::Newline => {
                    self.advance();
                }
                TokenType::Hash => {
                    self.advance();
                }
                _ => match self.parse_stmt() {
                    Ok(stmt) => stmts.push(stmt),
                    Err(e) => {
                        errors.push(e);
                        while self.current.token_type != TokenType::Newline
                            && self.current.token_type != TokenType::Eof
                        {
                            self.advance();
                        }
                    }
                },
            }
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        Ok(Program::new(stmts))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_tag() {
        let input = "[SAY: hello]";
        let lex = Lexer::new(input);
        let parser = Parser::new(lex);
        let program = parser.parse().unwrap();
        assert_eq!(program.stmts.len(), 1);
    }

    #[test]
    fn test_parse_number() {
        let input = "[MUL: 3 4]";
        let lex = Lexer::new(input);
        let parser = Parser::new(lex);
        let program = parser.parse().unwrap();
        assert_eq!(program.stmts.len(), 1);
    }

    #[test]
    fn test_parse_multi_line() {
        let input = "[DEF: hello]\n[SAY: world]";
        let lex = Lexer::new(input);
        let parser = Parser::new(lex);
        let program = parser.parse().unwrap();
        assert_eq!(program.stmts.len(), 2);
    }
}
