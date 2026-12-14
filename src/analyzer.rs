use crate::ast::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
struct SymbolInfo {
    mutable: bool,
    ty: Type,
}

pub struct Analyzer {
    scopes: Vec<HashMap<String, SymbolInfo>>,
    structs: HashMap<String, Vec<(String, Type)>>,
    is_freestanding: bool,
}

impl Analyzer {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            structs: HashMap::new(),
            is_freestanding: false,
        }
    }

    pub fn analyze(&mut self, program: &Program) -> Result<(), String> {
        self.is_freestanding = program.is_freestanding;
        self.register_builtins();

        for stmt in &program.statements {
            if let Stmt::StructDecl { name, fields, .. } = stmt {
                self.structs.insert(name.clone(), fields.clone());
            }
        }

        for stmt in &program.statements {
            self.check_stmt(stmt)?;
        }

        Ok(())
    }

    fn register_builtins(&mut self) {
        let builtins = [
            "print", "input", "to_int", "to_float", "to_str", "sleep", "time_now", "exec", "env",
            "mem_alloc", "mem_free", "rand", "sqrt", "sin", "cos", "tan", "lerp", "clamp", "dot",
            "cross", "read_file", "write_file", "append_file", "exists", "read_bytes",
            "write_bytes", "split", "join", "contains", "replace", "json_parse",
            "json_stringify", "http_get", "http_post", "server_start", "tcp_connect", "udp_send",
            "udp_recv", "window_open", "window_should_close", "clear", "draw_rect",
            "draw_circle", "draw_sprite", "draw_text", "is_key_down", "mouse_pos", "beep",
            "init_3d", "camera_update", "draw_cube", "draw_sphere", "load_obj", "draw_mesh",
            "set_light", "set_fog", "load_texture", "load_shader", "mem_read", "mem_write",
            "port_in_u8", "port_out_u8", "port_in_u16", "port_out_u16", "port_in_u32",
            "port_out_u32", "len", "Vec2", "Vec3", "Mat4", "Color", "Camera3D",
        ];

        if let Some(global) = self.scopes.first_mut() {
            for b in builtins {
                global.insert(
                    b.to_string(),
                    SymbolInfo {
                        mutable: false,
                        ty: Type::Any,
                    },
                );
            }
        }
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn define(&mut self, name: String, mutable: bool, ty: Type) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, SymbolInfo { mutable, ty });
        }
    }

    fn lookup(&self, name: &str) -> Option<&SymbolInfo> {
        for scope in self.scopes.iter().rev() {
            if let Some(info) = scope.get(name) {
                return Some(info);
            }
        }
        None
    }

    fn check_stmt(&mut self, stmt: &Stmt) -> Result<(), String> {
        match stmt {
            Stmt::Import { target, is_file } => {
                if !is_file
                    && self.is_freestanding
                    && matches!(target.as_str(), "net" | "fs" | "gfx2d" | "gfx3d")
                {
                    return Err(format!(
                        "Semantic Error: Module '{}' requires an OS and cannot be used in @freestanding kernel mode.",
                        target
                    ));
                }
            }
            Stmt::VarDecl {
                name,
                mutable,
                ty,
                value,
            } => {
                self.check_expr(value)?;
                self.define(name.clone(), *mutable, ty.clone());
            }
            Stmt::Assign { target, value, .. } => {
                self.check_expr(value)?;
                if let Expr::Ident(name) = target {
                    if let Some(info) = self.lookup(name) {
                        if !info.mutable {
                            return Err(format!(
                                "Semantic Error: Cannot assign to immutable variable '{}'. Hint: Declare it with 'var {} = ...' instead of 'let'.",
                                name, name
                            ));
                        }
                    }
                }
            }
            Stmt::FnDecl {
                name,
                params,
                ret_type,
                body,
                ..
            } => {
                self.define(name.clone(), false, ret_type.clone());
                self.push_scope();
                for (pname, ptype) in params {
                    self.define(pname.clone(), true, ptype.clone());
                }
                for s in body {
                    self.check_stmt(s)?;
                }
                self.pop_scope();
            }
            Stmt::ExternFn { name, ret_type, .. } => {
                self.define(name.clone(), false, ret_type.clone());
            }
            Stmt::StructDecl {
                name,
                fields,
                methods,
                ..
            } => {
                self.define(name.clone(), false, Type::Custom(name.clone()));
                for m in methods {
                    if let Stmt::FnDecl {
                        params,
                        ret_type,
                        body,
                        ..
                    } = m
                    {
                        self.push_scope();
                        self.define("self".to_string(), true, Type::Custom(name.clone()));
                        for (pname, ptype) in params {
                            self.define(pname.clone(), true, ptype.clone());
                        }
                        for (fname, ftype) in fields {
                            self.define(fname.clone(), true, ftype.clone());
                        }
                        for s in body {
                            self.check_stmt(s)?;
                        }
                        self.pop_scope();
                    }
                }
            }
            Stmt::If {
                cond,
                then_body,
                elif_branches,
                else_body,
            } => {
                self.check_expr(cond)?;
                self.push_scope();
                for s in then_body {
                    self.check_stmt(s)?;
                }
                self.pop_scope();

                for (econd, ebody) in elif_branches {
                    self.check_expr(econd)?;
                    self.push_scope();
                    for s in ebody {
                        self.check_stmt(s)?;
                    }
                    self.pop_scope();
                }

                if let Some(ebody) = else_body {
                    self.push_scope();
                    for s in ebody {
                        self.check_stmt(s)?;
                    }
                    self.pop_scope();
                }
            }
            Stmt::While { cond, body } => {
                self.check_expr(cond)?;
                self.push_scope();
                for s in body {
                    self.check_stmt(s)?;
                }
                self.pop_scope();
            }
            Stmt::ForRange {
                var_name,
                start,
                end,
                body,
            } => {
                self.check_expr(start)?;
                self.check_expr(end)?;
                self.push_scope();
                self.define(var_name.clone(), true, Type::Int);
                for s in body {
                    self.check_stmt(s)?;
                }
                self.pop_scope();
            }
            Stmt::ForEach {
                var_name,
                iterable,
                body,
            } => {
                self.check_expr(iterable)?;
                self.push_scope();
                self.define(var_name.clone(), true, Type::Any);
                for s in body {
                    self.check_stmt(s)?;
                }
                self.pop_scope();
            }
            Stmt::LoopHz { dt_var, body, .. } => {
                if self.is_freestanding {
                    return Err(
                        "Semantic Error: 'loop <Hz>' requires an OS clock and cannot be used in @freestanding mode."
                            .to_string(),
                    );
                }
                self.push_scope();
                self.define(dt_var.clone(), false, Type::Float);
                for s in body {
                    self.check_stmt(s)?;
                }
                self.pop_scope();
            }
            Stmt::Bench { body, .. } => {
                self.push_scope();
                for s in body {
                    self.check_stmt(s)?;
                }
                self.pop_scope();
            }
            Stmt::StateMachine { states, .. } => {
                for (_, sbody) in states {
                    self.push_scope();
                    for s in sbody {
                        self.check_stmt(s)?;
                    }
                    self.pop_scope();
                }
            }
            Stmt::TryCatch {
                try_body,
                err_var,
                catch_body,
            } => {
                self.push_scope();
                for s in try_body {
                    self.check_stmt(s)?;
                }
                self.pop_scope();

                self.push_scope();
                self.define(err_var.clone(), false, Type::Str);
                for s in catch_body {
                    self.check_stmt(s)?;
                }
                self.pop_scope();
            }
            Stmt::Spawn(expr) | Stmt::ExprStmt(expr) => {
                self.check_expr(expr)?;
            }
            Stmt::Return(Some(expr)) => {
                self.check_expr(expr)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn check_expr(&self, expr: &Expr) -> Result<(), String> {
        match expr {
            Expr::List(items) => {
                if self.is_freestanding {
                    return Err(
                        "Semantic Error: Dynamic lists require heap allocation and cannot be used in @freestanding mode."
                            .to_string(),
                    );
                }
                for item in items {
                    self.check_expr(item)?;
                }
            }
            Expr::Map(pairs) => {
                if self.is_freestanding {
                    return Err(
                        "Semantic Error: Dynamic maps require heap allocation and cannot be used in @freestanding mode."
                            .to_string(),
                    );
                }
                for (k, v) in pairs {
                    self.check_expr(k)?;
                    self.check_expr(v)?;
                }
            }
            Expr::Binary { left, right, .. } => {
                self.check_expr(left)?;
                self.check_expr(right)?;
            }
            Expr::Unary { expr, .. } | Expr::OrReturn(expr) => {
                self.check_expr(expr)?;
            }
            Expr::Call { callee, args, .. } => {
                self.check_expr(callee)?;
                for arg in args {
                    self.check_expr(arg)?;
                }
            }
            Expr::FieldAccess { object, .. } => {
                self.check_expr(object)?;
            }
            Expr::Index { object, index } => {
                self.check_expr(object)?;
                self.check_expr(index)?;
            }
            Expr::Coalesce { left, default } => {
                self.check_expr(left)?;
                self.check_expr(default)?;
            }
            _ => {}
        }
        Ok(())
    }
}