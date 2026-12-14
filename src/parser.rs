use crate::ast::*;
use crate::lexer::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn parse_program(&mut self) -> Result<Program, String> {
        let mut is_freestanding = false;
        let mut statements = Vec::new();

        self.skip_newlines();
        while !self.is_eof() {
            if let TokenKind::Attr(attr) = &self.peek().kind {
                if attr == "freestanding" {
                    is_freestanding = true;
                    self.advance();
                    self.skip_newlines();
                    continue;
                }
            }
            statements.push(self.parse_stmt()?);
            self.skip_newlines();
        }

        Ok(Program {
            is_freestanding,
            statements,
        })
    }

    fn peek(&self) -> &Token {
        self.tokens
            .get(self.pos)
            .unwrap_or_else(|| self.tokens.last().unwrap())
    }

    fn peek_next(&self) -> Option<&Token> {
        self.tokens.get(self.pos + 1)
    }

    fn advance(&mut self) -> &Token {
        let tok = &self.tokens[self.pos];
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn is_eof(&self) -> bool {
        self.peek().kind == TokenKind::Eof
    }

    fn skip_newlines(&mut self) {
        while self.peek().kind == TokenKind::Newline {
            self.advance();
        }
    }

    fn expect(&mut self, expected: TokenKind, msg: &str) -> Result<Token, String> {
        let tok = self.peek().clone();
        if tok.kind == expected {
            self.advance();
            Ok(tok)
        } else {
            Err(format!(
                "[line {}:{}] Syntax Error: {}. Found {:?}",
                tok.line, tok.col, msg, tok.kind
            ))
        }
    }

    fn expect_ident(&mut self, msg: &str) -> Result<String, String> {
        let tok = self.peek().clone();
        if let TokenKind::Ident(name) = tok.kind {
            self.advance();
            Ok(name)
        } else {
            Err(format!(
                "[line {}:{}] Syntax Error: {}. Found {:?}",
                tok.line, tok.col, msg, tok.kind
            ))
        }
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>, String> {
        self.expect(TokenKind::Colon, "Expected ':' before code block")?;
        self.expect(TokenKind::Newline, "Expected newline after ':'")?;
        self.skip_newlines();
        self.expect(TokenKind::Indent, "Expected indented block (4 spaces)")?;

        let mut stmts = Vec::new();
        while !self.is_eof() && self.peek().kind != TokenKind::Dedent {
            stmts.push(self.parse_stmt()?);
            self.skip_newlines();
        }
        self.expect(TokenKind::Dedent, "Expected dedent at end of block")?;
        Ok(stmts)
    }

    fn parse_raw_block(&mut self) -> Result<Vec<String>, String> {
        self.expect(TokenKind::Colon, "Expected ':' before raw block")?;
        self.expect(TokenKind::Newline, "Expected newline after ':'")?;
        self.skip_newlines();
        self.expect(TokenKind::Indent, "Expected indented block")?;

        let mut lines = Vec::new();
        let mut current_line = String::new();
        while !self.is_eof() && self.peek().kind != TokenKind::Dedent {
            let tok = self.advance().clone();
            match tok.kind {
                TokenKind::Newline => {
                    if !current_line.trim().is_empty() {
                        lines.push(current_line.trim().to_string());
                    }
                    current_line.clear();
                }
                TokenKind::Str(s) => current_line.push_str(&format!("\"{}\" ", s)),
                TokenKind::Ident(s) => current_line.push_str(&format!("{} ", s)),
                TokenKind::Int(n) => current_line.push_str(&format!("{} ", n)),
                TokenKind::Comma => current_line.push_str(", "),
                TokenKind::LParen => current_line.push('('),
                TokenKind::RParen => current_line.push(')'),
                TokenKind::Plus => current_line.push('+'),
                TokenKind::Minus => current_line.push('-'),
                TokenKind::Star => current_line.push('*'),
                TokenKind::Eq => current_line.push('='),
                _ => {}
            }
        }
        if !current_line.trim().is_empty() {
            lines.push(current_line.trim().to_string());
        }
        self.expect(TokenKind::Dedent, "Expected dedent at end of block")?;
        Ok(lines)
    }

    fn parse_type(&mut self) -> Result<Type, String> {
        let name = self.expect_ident("Expected type name")?;
        let ty = match name.as_str() {
            "int" => Type::Int,
            "float" => Type::Float,
            "bool" => Type::Bool,
            "str" => Type::Str,
            "void" => Type::Void,
            "any" => Type::Any,
            "u8" => Type::U8,
            "u16" => Type::U16,
            "u32" => Type::U32,
            "u64" => Type::U64,
            "i8" => Type::I8,
            "i16" => Type::I16,
            "i32" => Type::I32,
            "i64" => Type::I64,
            "usize" => Type::Usize,
            "ptr" => {
                if self.peek().kind == TokenKind::Lt {
                    self.advance();
                    let inner = self.parse_type()?;
                    self.expect(TokenKind::Gt, "Expected '>' after ptr type")?;
                    Type::Ptr(Box::new(inner))
                } else {
                    Type::Ptr(Box::new(Type::Void))
                }
            }
            "list" => {
                self.expect(TokenKind::Lt, "Expected '<' after list")?;
                let inner = self.parse_type()?;
                self.expect(TokenKind::Gt, "Expected '>' after list type")?;
                Type::List(Box::new(inner))
            }
            other => Type::Custom(other.to_string()),
        };
        Ok(ty)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, String> {
        let mut attrs = Vec::new();
        while let TokenKind::Attr(a) = &self.peek().kind {
            attrs.push(a.clone());
            self.advance();
            self.skip_newlines();
        }

        match self.peek().kind.clone() {
            TokenKind::Import => {
                self.advance();
                match self.peek().kind.clone() {
                    TokenKind::Str(path) => {
                        self.advance();
                        Ok(Stmt::Import {
                            target: path,
                            is_file: true,
                        })
                    }
                    TokenKind::Ident(module) => {
                        self.advance();
                        Ok(Stmt::Import {
                            target: module,
                            is_file: false,
                        })
                    }
                    _ => Err("Expected module name or file path after 'import'".to_string()),
                }
            }
            TokenKind::Let | TokenKind::Var => {
                let mutable = self.peek().kind == TokenKind::Var;
                self.advance();
                let name = self.expect_ident("Expected variable name")?;
                let ty = if self.peek().kind == TokenKind::Colon {
                    self.advance();
                    self.parse_type()?
                } else {
                    Type::Inferred
                };
                self.expect(TokenKind::Eq, "Expected '=' in variable declaration")?;
                let value = self.parse_expr()?;
                Ok(Stmt::VarDecl {
                    name,
                    mutable,
                    ty,
                    value,
                })
            }
            TokenKind::Extern => {
                self.advance();
                self.expect(TokenKind::Fn, "Expected 'fn' after 'extern'")?;
                let name = self.expect_ident("Expected function name")?;
                let (params, ret_type) = self.parse_fn_signature()?;
                Ok(Stmt::ExternFn {
                    name,
                    params,
                    ret_type,
                })
            }
            TokenKind::Fn => self.parse_fn_decl(attrs),
            TokenKind::Struct => {
                let packed = attrs.contains(&"packed".to_string());
                self.advance();
                let name = self.expect_ident("Expected struct name")?;
                self.expect(TokenKind::Colon, "Expected ':' after struct name")?;
                self.expect(TokenKind::Newline, "Expected newline")?;
                self.skip_newlines();
                self.expect(TokenKind::Indent, "Expected indented struct body")?;

                let mut fields = Vec::new();
                let mut methods = Vec::new();
                while !self.is_eof() && self.peek().kind != TokenKind::Dedent {
                    if self.peek().kind == TokenKind::Fn {
                        methods.push(self.parse_fn_decl(Vec::new())?);
                    } else {
                        let fname = self.expect_ident("Expected field name")?;
                        self.expect(TokenKind::Colon, "Expected ':' after field name")?;
                        let ftype = self.parse_type()?;
                        fields.push((fname, ftype));
                    }
                    self.skip_newlines();
                }
                self.expect(TokenKind::Dedent, "Expected dedent after struct")?;
                Ok(Stmt::StructDecl {
                    packed,
                    name,
                    fields,
                    methods,
                })
            }
            TokenKind::If => {
                self.advance();
                let cond = self.parse_expr()?;
                let then_body = self.parse_block()?;
                let mut elif_branches = Vec::new();
                let mut else_body = None;
                self.skip_newlines();
                while self.peek().kind == TokenKind::Elif {
                    self.advance();
                    let econd = self.parse_expr()?;
                    let ebody = self.parse_block()?;
                    elif_branches.push((econd, ebody));
                    self.skip_newlines();
                }
                if self.peek().kind == TokenKind::Else {
                    self.advance();
                    else_body = Some(self.parse_block()?);
                }
                Ok(Stmt::If {
                    cond,
                    then_body,
                    elif_branches,
                    else_body,
                })
            }
            TokenKind::While => {
                self.advance();
                let cond = self.parse_expr()?;
                let body = self.parse_block()?;
                Ok(Stmt::While { cond, body })
            }
            TokenKind::For => {
                self.advance();
                let var_name = self.expect_ident("Expected loop variable name")?;
                self.expect(TokenKind::In, "Expected 'in' in for loop")?;
                let first = self.parse_expr()?;
                if self.peek().kind == TokenKind::DotDot {
                    self.advance();
                    let end = self.parse_expr()?;
                    let body = self.parse_block()?;
                    Ok(Stmt::ForRange {
                        var_name,
                        start: first,
                        end,
                        body,
                    })
                } else {
                    let body = self.parse_block()?;
                    Ok(Stmt::ForEach {
                        var_name,
                        iterable: first,
                        body,
                    })
                }
            }
            TokenKind::Loop => {
                self.advance();
                let hz = match self.peek().kind {
                    TokenKind::Uncapped => {
                        self.advance();
                        None
                    }
                    TokenKind::Int(n) => {
                        self.advance();
                        Some(n as u32)
                    }
                    _ => {
                        return Err(
                            "Expected Hz number (e.g. 60, 144) or 'uncapped' after 'loop'"
                                .to_string(),
                        )
                    }
                };
                self.expect(TokenKind::As, "Expected 'as' after loop rate")?;
                let dt_var = self.expect_ident("Expected delta-time variable name (e.g. dt)")?;
                let body = self.parse_block()?;
                Ok(Stmt::LoopHz { hz, dt_var, body })
            }
            TokenKind::Bench => {
                self.advance();
                let label = match self.peek().kind.clone() {
                    TokenKind::Str(s) => {
                        self.advance();
                        s
                    }
                    _ => return Err("Expected benchmark label string after 'bench'".to_string()),
                };
                let body = self.parse_block()?;
                Ok(Stmt::Bench { label, body })
            }
            TokenKind::State => {
                self.advance();
                let name = self.expect_ident("Expected state machine name")?;
                self.expect(TokenKind::Colon, "Expected ':' after state name")?;
                self.expect(TokenKind::Newline, "Expected newline")?;
                self.skip_newlines();
                self.expect(TokenKind::Indent, "Expected indented states")?;
                let mut states = Vec::new();
                while !self.is_eof() && self.peek().kind != TokenKind::Dedent {
                    let sname = self.expect_ident("Expected state branch name")?;
                    let sbody = self.parse_block()?;
                    states.push((sname, sbody));
                    self.skip_newlines();
                }
                self.expect(TokenKind::Dedent, "Expected dedent after state machine")?;
                Ok(Stmt::StateMachine { name, states })
            }
            TokenKind::Goto => {
                self.advance();
                let target = self.expect_ident("Expected target state name after 'goto'")?;
                Ok(Stmt::Goto(target))
            }
            TokenKind::Try => {
                self.advance();
                let try_body = self.parse_block()?;
                self.skip_newlines();
                self.expect(TokenKind::Catch, "Expected 'catch' after 'try' block")?;
                let err_var = self.expect_ident("Expected error variable name after 'catch'")?;
                let catch_body = self.parse_block()?;
                Ok(Stmt::TryCatch {
                    try_body,
                    err_var,
                    catch_body,
                })
            }
            TokenKind::Spawn => {
                self.advance();
                let expr = self.parse_expr()?;
                Ok(Stmt::Spawn(expr))
            }
            TokenKind::Asm => {
                self.advance();
                Ok(Stmt::Asm(self.parse_raw_block()?))
            }
            TokenKind::UnsafeCpp => {
                self.advance();
                Ok(Stmt::UnsafeCpp(self.parse_raw_block()?))
            }
            TokenKind::Return => {
                self.advance();
                if matches!(
                    self.peek().kind,
                    TokenKind::Newline | TokenKind::Eof | TokenKind::Dedent
                ) {
                    Ok(Stmt::Return(None))
                } else {
                    Ok(Stmt::Return(Some(self.parse_expr()?)))
                }
            }
            TokenKind::Break => {
                self.advance();
                Ok(Stmt::Break)
            }
            TokenKind::Continue => {
                self.advance();
                Ok(Stmt::Continue)
            }
            _ => {
                let expr = self.parse_expr()?;
                let op = match self.peek().kind {
                    TokenKind::Eq => Some(AssignOp::Assign),
                    TokenKind::PlusEq => Some(AssignOp::AddAssign),
                    TokenKind::MinusEq => Some(AssignOp::SubAssign),
                    TokenKind::StarEq => Some(AssignOp::MulAssign),
                    TokenKind::SlashEq => Some(AssignOp::DivAssign),
                    _ => None,
                };
                if let Some(assign_op) = op {
                    self.advance();
                    let val = self.parse_expr()?;
                    Ok(Stmt::Assign {
                        target: expr,
                        op: assign_op,
                        value: val,
                    })
                } else {
                    Ok(Stmt::ExprStmt(expr))
                }
            }
        }
    }

    fn parse_fn_signature(&mut self) -> Result<(Vec<(String, Type)>, Type), String> {
        self.expect(TokenKind::LParen, "Expected '('")?;
        let mut params = Vec::new();
        if self.peek().kind != TokenKind::RParen {
            loop {
                let pname = self.expect_ident("Expected parameter name")?;
                let ptype = if self.peek().kind == TokenKind::Colon {
                    self.advance();
                    self.parse_type()?
                } else {
                    Type::Any
                };
                params.push((pname, ptype));
                if self.peek().kind == TokenKind::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(TokenKind::RParen, "Expected ')'")?;
        let ret_type = if self.peek().kind == TokenKind::Arrow {
            self.advance();
            self.parse_type()?
        } else {
            Type::Void
        };
        Ok((params, ret_type))
    }

    fn parse_fn_decl(&mut self, attrs: Vec<String>) -> Result<Stmt, String> {
        self.advance(); // consume 'fn'
        let name = self.expect_ident("Expected function name")?;
        let (params, ret_type) = self.parse_fn_signature()?;
        let body = self.parse_block()?;
        Ok(Stmt::FnDecl {
            attrs,
            name,
            params,
            ret_type,
            body,
        })
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_or()?;
        if self.peek().kind == TokenKind::QuestionQ {
            self.advance();
            let default = self.parse_or()?;
            expr = Expr::Coalesce {
                left: Box::new(expr),
                default: Box::new(default),
            };
        }
        if self.peek().kind == TokenKind::Or
            && self.peek_next().map(|t| &t.kind) == Some(&TokenKind::Return)
        {
            self.advance();
            self.advance();
            expr = Expr::OrReturn(Box::new(expr));
        }
        Ok(expr)
    }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_and()?;
        while self.peek().kind == TokenKind::Or
            && self.peek_next().map(|t| &t.kind) != Some(&TokenKind::Return)
        {
            self.advance();
            let right = self.parse_and()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: BinaryOp::Or,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_equality()?;
        while self.peek().kind == TokenKind::And {
            self.advance();
            let right = self.parse_equality()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: BinaryOp::And,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_comparison()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::EqEq => BinaryOp::Eq,
                TokenKind::NotEq => BinaryOp::NotEq,
                _ => break,
            };
            self.advance();
            let right = self.parse_comparison()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_term()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Lt => BinaryOp::Lt,
                TokenKind::Gt => BinaryOp::Gt,
                TokenKind::LtEq => BinaryOp::LtEq,
                TokenKind::GtEq => BinaryOp::GtEq,
                _ => break,
            };
            self.advance();
            let right = self.parse_term()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_factor()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_factor()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Star => BinaryOp::Mul,
                TokenKind::Slash => BinaryOp::Div,
                TokenKind::Percent => BinaryOp::Mod,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        match self.peek().kind {
            TokenKind::Minus => {
                self.advance();
                Ok(Expr::Unary {
                    op: UnaryOp::Neg,
                    expr: Box::new(self.parse_unary()?),
                })
            }
            TokenKind::Not => {
                self.advance();
                Ok(Expr::Unary {
                    op: UnaryOp::Not,
                    expr: Box::new(self.parse_unary()?),
                })
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_primary()?;
        loop {
            match self.peek().kind {
                TokenKind::Dot => {
                    self.advance();
                    let field = self.expect_ident("Expected field or method name after '.'")?;
                    expr = Expr::FieldAccess {
                        object: Box::new(expr),
                        field,
                    };
                }
                TokenKind::LBracket => {
                    self.advance();
                    let index = self.parse_expr()?;
                    self.expect(TokenKind::RBracket, "Expected ']'")?;
                    expr = Expr::Index {
                        object: Box::new(expr),
                        index: Box::new(index),
                    };
                }
                TokenKind::LParen => {
                    self.advance();
                    let mut args = Vec::new();
                    if self.peek().kind != TokenKind::RParen {
                        loop {
                            args.push(self.parse_expr()?);
                            if self.peek().kind == TokenKind::Comma {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(TokenKind::RParen, "Expected ')'")?;
                    expr = Expr::Call {
                        callee: Box::new(expr),
                        type_args: Vec::new(),
                        args,
                    };
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        let tok = self.advance().clone();
        match tok.kind {
            TokenKind::Int(n) => Ok(Expr::Int(n)),
            TokenKind::Float(f) => Ok(Expr::Float(f)),
            TokenKind::True => Ok(Expr::Bool(true)),
            TokenKind::False => Ok(Expr::Bool(false)),
            TokenKind::Str(s) => Ok(Expr::Str(s)),
            TokenKind::Ident(name) => {
                // Support generic call like mem_read(0xB8000)
                if self.peek().kind == TokenKind::Lt
                    && matches!(name.as_str(), "mem_read" | "mem_write" | "cast")
                {
                    self.advance();
                    let ty = self.parse_type()?;
                    self.expect(TokenKind::Gt, "Expected '>' after generic type argument")?;
                    self.expect(TokenKind::LParen, "Expected '(' after generic call")?;
                    let mut args = Vec::new();
                    if self.peek().kind != TokenKind::RParen {
                        loop {
                            args.push(self.parse_expr()?);
                            if self.peek().kind == TokenKind::Comma {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(TokenKind::RParen, "Expected ')'")?;
                    Ok(Expr::Call {
                        callee: Box::new(Expr::Ident(name)),
                        type_args: vec![ty],
                        args,
                    })
                } else {
                    Ok(Expr::Ident(name))
                }
            }
            TokenKind::LParen => {
                let e = self.parse_expr()?;
                self.expect(TokenKind::RParen, "Expected ')'")?;
                Ok(e)
            }
            TokenKind::LBracket => {
                let mut items = Vec::new();
                if self.peek().kind != TokenKind::RBracket {
                    loop {
                        items.push(self.parse_expr()?);
                        if self.peek().kind == TokenKind::Comma {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }
                self.expect(TokenKind::RBracket, "Expected ']'")?;
                Ok(Expr::List(items))
            }
            TokenKind::LBrace => {
                let mut pairs = Vec::new();
                if self.peek().kind != TokenKind::RBrace {
                    loop {
                        let k = self.parse_expr()?;
                        self.expect(TokenKind::Colon, "Expected ':' in map literal")?;
                        let v = self.parse_expr()?;
                        pairs.push((k, v));
                        if self.peek().kind == TokenKind::Comma {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }
                self.expect(TokenKind::RBrace, "Expected '}'")?;
                Ok(Expr::Map(pairs))
            }
            _ => Err(format!(
                "[line {}:{}] Unexpected token {:?} in expression",
                tok.line, tok.col, tok.kind
            )),
        }
    }
}