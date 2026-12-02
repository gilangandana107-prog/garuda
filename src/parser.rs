//! Parser rekursif-turun Wing.

use crate::ast::{Expr, Stmt};
use crate::lexer::{Tok, Token};
use crate::WingError;

pub struct Parser {
    toks: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(toks: Vec<Token>) -> Self {
        Parser { toks, pos: 0 }
    }

    fn peek(&self) -> &Tok {
        &self.toks[self.pos].tok
    }

    fn peek2(&self) -> &Tok {
        let i = (self.pos + 1).min(self.toks.len() - 1);
        &self.toks[i].tok
    }

    fn line(&self) -> usize {
        self.toks[self.pos].line
    }

    fn advance(&mut self) -> Tok {
        let t = self.toks[self.pos].tok.clone();
        if self.pos + 1 < self.toks.len() {
            self.pos += 1;
        }
        t
    }

    fn at_eof(&self) -> bool {
        matches!(self.peek(), Tok::Eof)
    }

    fn is_punct(&self, s: &str) -> bool {
        matches!(self.peek(), Tok::Punct(p) if p == s)
    }

    fn is_word(&self, s: &str) -> bool {
        matches!(self.peek(), Tok::Word(w) if w == s)
    }

    fn eat_punct(&mut self, s: &str) -> bool {
        if self.is_punct(s) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect_punct(&mut self, s: &str) -> Result<(), WingError> {
        if self.eat_punct(s) {
            Ok(())
        } else {
            Err(WingError::new(format!("mengharapkan '{s}'"), self.line()))
        }
    }

    fn expect_word(&mut self) -> Result<String, WingError> {
        match self.advance() {
            Tok::Word(w) => Ok(w),
            other => Err(WingError::new(format!("mengharapkan nama, dapat {other:?}"), self.line())),
        }
    }

    fn eat_semi(&mut self) {
        self.eat_punct(";");
    }

    /// Baca `{ ... }` berisi pernyataan.
    fn block(&mut self) -> Result<Vec<Stmt>, WingError> {
        self.expect_punct("{")?;
        let mut stmts = Vec::new();
        while !self.is_punct("}") && !self.at_eof() {
            stmts.push(self.statement()?);
            self.eat_semi();
        }
        self.expect_punct("}")?;
        Ok(stmts)
    }

    pub fn parse_program(&mut self) -> Result<Vec<Stmt>, WingError> {
        let mut stmts = Vec::new();
        while !self.at_eof() {
            if self.eat_punct("}") {
                return Err(WingError::new("'}' tak terduga", self.line()));
            }
            stmts.push(self.statement()?);
            self.eat_semi();
        }
        Ok(stmts)
    }

    fn statement(&mut self) -> Result<Stmt, WingError> {
        if self.eat_punct("{") {
            let mut stmts = Vec::new();
            while !self.is_punct("}") && !self.at_eof() {
                stmts.push(self.statement()?);
                self.eat_semi();
            }
            self.expect_punct("}")?;
            return Ok(Stmt::Block(stmts));
        }
        if let Tok::Word(w) = self.peek().clone() {
            match w.as_str() {
                "let" | "var" => {
                    self.advance();
                    let name = self.expect_word()?;
                    self.expect_punct("=")?;
                    let e = self.expression()?;
                    return Ok(Stmt::Let(name, e));
                }
                "fn" => {
                    self.advance();
                    let name = self.expect_word()?;
                    let params = self.param_list()?;
                    let body = self.block()?;
                    return Ok(Stmt::Fn(name, params, body));
                }
                "if" => {
                    self.advance();
                    let cond = self.expression()?;
                    let then = self.block()?;
                    let els = if self.is_word("else") {
                        self.advance();
                        if self.is_word("if") {
                            Some(vec![self.statement()?])
                        } else {
                            Some(self.block()?)
                        }
                    } else {
                        None
                    };
                    return Ok(Stmt::If(cond, then, els));
                }
                "while" => {
                    self.advance();
                    let cond = self.expression()?;
                    let body = self.block()?;
                    return Ok(Stmt::While(cond, body));
                }
                "for" => {
                    self.advance();
                    let name = self.expect_word()?;
                    if !self.is_word("in") {
                        return Err(WingError::new("harap 'in' setelah nama loop", self.line()));
                    }
                    self.advance();
                    let iter = self.expression()?;
                    let body = self.block()?;
                    return Ok(Stmt::For(name, iter, body));
                }
                "return" => {
                    self.advance();
                    if self.is_punct("}") || self.is_punct(";") || self.at_eof() {
                        return Ok(Stmt::Return(None));
                    }
                    return Ok(Stmt::Return(Some(self.expression()?)));
                }
                "break" => {
                    self.advance();
                    return Ok(Stmt::Break);
                }
                "continue" => {
                    self.advance();
                    return Ok(Stmt::Continue);
                }
                _ => {}
            }
            // Penugasan: `nama = expr` (hanya identifier).
            if matches!(self.peek2(), Tok::Punct(p) if p == "=") {
                let name = self.expect_word()?;
                self.advance(); // '='
                let e = self.expression()?;
                return Ok(Stmt::Assign(name, e));
            }
        }
        Ok(Stmt::Expr(self.expression()?))
    }

    fn param_list(&mut self) -> Result<Vec<String>, WingError> {
        self.expect_punct("(")?;
        let mut params = Vec::new();
        while !self.is_punct(")") && !self.at_eof() {
            params.push(self.expect_word()?);
            if !self.eat_punct(",") {
                break;
            }
        }
        self.expect_punct(")")?;
        Ok(params)
    }

    fn expression(&mut self) -> Result<Expr, WingError> {
        self.or()
    }

    fn binop(
        &mut self,
        sub: fn(&mut Self) -> Result<Expr, WingError>,
        ops: &[&str],
    ) -> Result<Expr, WingError> {
        let mut left = sub(self)?;
        loop {
            let op = match self.peek() {
                Tok::Punct(p) if ops.contains(&p.as_str()) => p.clone(),
                _ => break,
            };
            self.advance();
            let right = sub(self)?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn or(&mut self) -> Result<Expr, WingError> {
        self.binop(Self::and, &["||"])
    }

    fn and(&mut self) -> Result<Expr, WingError> {
        self.binop(Self::equality, &["&&"])
    }

    fn equality(&mut self) -> Result<Expr, WingError> {
        self.binop(Self::comparison, &["==", "!="])
    }

    fn comparison(&mut self) -> Result<Expr, WingError> {
        self.binop(Self::term, &["<", ">", "<=", ">="])
    }

    fn term(&mut self) -> Result<Expr, WingError> {
        self.binop(Self::factor, &["+", "-"])
    }

    fn factor(&mut self) -> Result<Expr, WingError> {
        self.binop(Self::unary, &["*", "/", "%"])
    }

    fn unary(&mut self) -> Result<Expr, WingError> {
        if let Tok::Punct(p) = self.peek() {
            if p == "-" || p == "!" {
                let op = p.clone();
                self.advance();
                let e = self.unary()?;
                return Ok(Expr::Unary(op, Box::new(e)));
            }
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Result<Expr, WingError> {
        let mut e = self.primary()?;
        loop {
            if self.is_punct("(") {
                let args = self.arg_list()?;
                e = Expr::Call(Box::new(e), args);
            } else if self.eat_punct("[") {
                let idx = self.expression()?;
                self.expect_punct("]")?;
                e = Expr::Index(Box::new(e), Box::new(idx));
            } else if self.eat_punct(".") {
                let name = self.expect_word()?;
                e = Expr::Field(Box::new(e), name);
            } else {
                break;
            }
        }
        Ok(e)
    }

    fn arg_list(&mut self) -> Result<Vec<Expr>, WingError> {
        self.expect_punct("(")?;
        let mut args = Vec::new();
        while !self.is_punct(")") && !self.at_eof() {
            args.push(self.expression()?);
            if !self.eat_punct(",") {
                break;
            }
        }
        self.expect_punct(")")?;
        Ok(args)
    }

    fn primary(&mut self) -> Result<Expr, WingError> {
        match self.advance() {
            Tok::Num(n) => Ok(Expr::Num(n)),
            Tok::Str(s) => Ok(Expr::Str(s)),
            Tok::Word(w) => match w.as_str() {
                "true" => Ok(Expr::Bool(true)),
                "false" => Ok(Expr::Bool(false)),
                "null" => Ok(Expr::Null),
                "fn" => {
                    let params = self.param_list()?;
                    let body = self.block()?;
                    Ok(Expr::Func(params, body))
                }
                _ => Ok(Expr::Ident(w)),
            },
            Tok::Punct(p) => match p.as_str() {
                "(" => {
                    let e = self.expression()?;
                    self.expect_punct(")")?;
                    Ok(e)
                }
                "[" => {
                    let mut items = Vec::new();
                    while !self.is_punct("]") && !self.at_eof() {
                        items.push(self.expression()?);
                        if !self.eat_punct(",") {
                            break;
                        }
                    }
                    self.expect_punct("]")?;
                    Ok(Expr::List(items))
                }
                _ => Err(WingError::new(format!("token tak terduga '{p}'"), self.line())),
            },
            // `advance` di EOF tak memajukan posisi, jadi tak bisa loop-hang.
            Tok::Eof => Err(WingError::new("akhir ekspresi tak terduga", self.line())),
        }
    }
}
