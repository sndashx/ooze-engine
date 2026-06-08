use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(String),
    Number(f64),
    Bool(bool),
    Ident(String),
    List(Vec<Value>),
    Block(Vec<Stmt>),
    Null,
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::String(s) => write!(f, "\"{}\"", s),
            Value::Number(n) => write!(f, "{}", n),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Ident(id) => write!(f, "{}", id),
            Value::List(items) => {
                write!(f, "[")?;
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", item)?;
                }
                write!(f, "]")
            }
            Value::Block(stmts) => {
                writeln!(f, "{{")?;
                for stmt in stmts {
                    writeln!(f, "  {}", stmt)?;
                }
                write!(f, "}}")
            }
            Value::Null => write!(f, "null"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Value(Value),
    Tag {
        name: String,
        args: Vec<Expr>,
        body: Option<Vec<Stmt>>,
    },
    List(Vec<Expr>),
    UnaryOp {
        op: String,
        expr: Box<Expr>,
    },
    BinOp {
        left: Box<Expr>,
        op: String,
        right: Box<Expr>,
    },
    Var(String),
    Assign {
        name: String,
        value: Box<Expr>,
    },
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Value(v) => write!(f, "{}", v),
            Expr::Tag { name, args, body } => {
                write!(f, "[{}", name)?;
                for arg in args {
                    write!(f, " {}", arg)?;
                }
                if let Some(stmts) = body {
                    write!(f, " ")?;
                    for stmt in stmts {
                        write!(f, " {}", stmt)?;
                    }
                }
                write!(f, "]")
            }
            Expr::List(items) => {
                write!(f, "(")?;
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        write!(f, " ")?;
                    }
                    write!(f, "{}", item)?;
                }
                write!(f, ")")
            }
            Expr::UnaryOp { op, expr } => write!(f, "({} {})", op, expr),
            Expr::BinOp { left, op, right } => write!(f, "({} {} {})", left, op, right),
            Expr::Var(name) => write!(f, "{}", name),
            Expr::Assign { name, value } => write!(f, "({} = {})", name, value),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Tag {
        name: String,
        args: Vec<Expr>,
        body: Option<Vec<Stmt>>,
    },
    Expr(Expr),
    Assign {
        name: String,
        value: Box<Expr>,
    },
    If {
        condition: Box<Expr>,
        then_branch: Vec<Stmt>,
        else_branch: Option<Vec<Stmt>>,
    },
    While {
        condition: Box<Expr>,
        body: Vec<Stmt>,
    },
    For {
        var: String,
        iter: Box<Expr>,
        body: Vec<Stmt>,
    },
    Return(Box<Expr>),
    Break,
    Continue,
}

impl fmt::Display for Stmt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Stmt::Tag { name, args, body } => {
                write!(f, "[{}", name)?;
                for arg in args {
                    write!(f, " {}", arg)?;
                }
                if let Some(stmts) = body {
                    for stmt in stmts {
                        write!(f, " {}", stmt)?;
                    }
                }
                write!(f, "]")
            }
            Stmt::Expr(e) => write!(f, "{}", e),
            Stmt::Assign { name, value } => write!(f, "({} = {})", name, value),
            Stmt::If {
                condition,
                then_branch,
                else_branch,
            } => {
                write!(f, "[IF {} ", condition)?;
                for stmt in then_branch {
                    write!(f, " {}", stmt)?;
                }
                if let Some(else_stmts) = else_branch {
                    write!(f, " [ELSE")?;
                    for stmt in else_stmts {
                        write!(f, " {}", stmt)?;
                    }
                    write!(f, "]")?;
                }
                write!(f, "]")
            }
            Stmt::While { condition, body } => {
                write!(f, "[WHILE {} ", condition)?;
                for stmt in body {
                    write!(f, " {}", stmt)?;
                }
                write!(f, "]")
            }
            Stmt::For { var, iter, body } => {
                write!(f, "[FOR {} {} ", var, iter)?;
                for stmt in body {
                    write!(f, " {}", stmt)?;
                }
                write!(f, "]")
            }
            Stmt::Return(e) => write!(f, "[RETURN {}]", e),
            Stmt::Break => write!(f, "[BREAK]"),
            Stmt::Continue => write!(f, "[CONTINUE]"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub stmts: Vec<Stmt>,
}

impl Program {
    pub fn new(stmts: Vec<Stmt>) -> Self {
        Self { stmts }
    }
}

impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for stmt in &self.stmts {
            writeln!(f, "{}", stmt)?;
        }
        Ok(())
    }
}
