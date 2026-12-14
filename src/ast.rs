#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int,
    Float,
    Bool,
    Str,
    Void,
    Any,
    U8,
    U16,
    U32,
    U64,
    I8,
    I16,
    I32,
    I64,
    Usize,
    Ptr(Box<Type>),
    List(Box<Type>),
    Map(Box<Type>, Box<Type>),
    Custom(String),
    Inferred,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub is_freestanding: bool,
    pub statements: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Import {
        target: String,
        is_file: bool,
    },
    VarDecl {
        name: String,
        mutable: bool,
        ty: Type,
        value: Expr,
    },
    Assign {
        target: Expr,
        op: AssignOp,
        value: Expr,
    },
    FnDecl {
        attrs: Vec<String>,
        name: String,
        params: Vec<(String, Type)>,
        ret_type: Type,
        body: Vec<Stmt>,
    },
    ExternFn {
        name: String,
        params: Vec<(String, Type)>,
        ret_type: Type,
    },
    StructDecl {
        packed: bool,
        name: String,
        fields: Vec<(String, Type)>,
        methods: Vec<Stmt>,
    },
    If {
        cond: Expr,
        then_body: Vec<Stmt>,
        elif_branches: Vec<(Expr, Vec<Stmt>)>,
        else_body: Option<Vec<Stmt>>,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
    ForRange {
        var_name: String,
        start: Expr,
        end: Expr,
        body: Vec<Stmt>,
    },
    ForEach {
        var_name: String,
        iterable: Expr,
        body: Vec<Stmt>,
    },
    LoopHz {
        hz: Option<u32>, // None = uncapped
        dt_var: String,
        body: Vec<Stmt>,
    },
    Bench {
        label: String,
        body: Vec<Stmt>,
    },
    StateMachine {
        name: String,
        states: Vec<(String, Vec<Stmt>)>,
    },
    Goto(String),
    TryCatch {
        try_body: Vec<Stmt>,
        err_var: String,
        catch_body: Vec<Stmt>,
    },
    Spawn(Expr),
    Asm(Vec<String>),
    UnsafeCpp(Vec<String>),
    Return(Option<Expr>),
    Break,
    Continue,
    ExprStmt(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub enum AssignOp {
    Assign,
    AddAssign,
    SubAssign,
    MulAssign,
    DivAssign,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    Ident(String),
    List(Vec<Expr>),
    Map(Vec<(Expr, Expr)>),
    Binary {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
    },
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Call {
        callee: Box<Expr>,
        type_args: Vec<Type>,
        args: Vec<Expr>,
    },
    FieldAccess {
        object: Box<Expr>,
        field: String,
    },
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },
    Coalesce {
        left: Box<Expr>,
        default: Box<Expr>,
    },
    OrReturn(Box<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    NotEq,
    Lt,
    Gt,
    LtEq,
    GtEq,
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Neg,
    Not,
}
