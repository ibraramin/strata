//! The V-lang abstract syntax tree, exactly as produced by the parser.
//!
//! The tree is a faithful, lossless-enough model of the frozen grammar in `docs/specs/LANGUAGE.md`
//! §4: no desugaring, no implicit nodes, no width/type inference. Every node carries a [`Span`].
//! Parentheses are not represented (the tree already fixes grouping).

use crate::diag::{FileId, Span};

/// An identifier with its source span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ident {
    /// Identifier text (ASCII, `[A-Za-z_][A-Za-z0-9_]*`).
    pub name: String,
    /// Where the identifier was written.
    pub span: Span,
}

/// A type as written in the source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeSyntax {
    /// Shape of the type.
    pub kind: TypeSyntaxKind,
    /// Span of the whole type.
    pub span: Span,
}

/// Shape of a [`TypeSyntax`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeSyntaxKind {
    /// A named type: primitive (`i32`, `bool`, …) or struct name.
    Named(Ident),
    /// `*T`.
    Pointer(Box<TypeSyntax>),
    /// `[T; N]` where `N` is a literal or a top-level `const` name (LANGUAGE.md §5 grants consts
    /// in array sizes; a literal is what the EBNF spells out).
    Array {
        /// Element type.
        elem: Box<TypeSyntax>,
        /// Array length.
        len: ArrayLen,
    },
}

/// Array length spelling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArrayLen {
    /// Integer literal length.
    Int {
        /// Literal value as written.
        value: u64,
        /// Span of the literal.
        span: Span,
    },
    /// A top-level `const` name.
    Const(Ident),
}

/// `#[name]` attribute (grammar: attributes precede `fn` only).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attr {
    /// Attribute name without `#[`/`]`.
    pub name: Ident,
}

/// One function parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    /// Parameter name.
    pub name: Ident,
    /// Parameter type.
    pub ty: TypeSyntax,
}

/// `fn` item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FnDef {
    /// Attributes in source order.
    pub attrs: Vec<Attr>,
    /// `extern` before `fn`.
    pub is_extern: bool,
    /// Function name.
    pub name: Ident,
    /// Parameters.
    pub params: Vec<Param>,
    /// `-> T` return type; `None` means `void`.
    pub ret: Option<TypeSyntax>,
    /// Body; `None` for `extern` declarations and for a body-less declaration (a later error).
    pub body: Option<Block>,
}

/// One struct field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDef {
    /// Field name.
    pub name: Ident,
    /// Field type.
    pub ty: TypeSyntax,
}

/// `struct` item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructDef {
    /// Struct name.
    pub name: Ident,
    /// Fields in declaration order.
    pub fields: Vec<FieldDef>,
}

/// `const` item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstDef {
    /// Constant name.
    pub name: Ident,
    /// Declared type.
    pub ty: TypeSyntax,
    /// Initializer expression.
    pub value: Expr,
}

/// `static [mut]` item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaticDef {
    /// Static name.
    pub name: Ident,
    /// `static mut` if true.
    pub mutable: bool,
    /// Declared type.
    pub ty: TypeSyntax,
    /// Initializer expression.
    pub value: Expr,
}

/// Payload of one top-level item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemKind {
    /// `const`
    Const(ConstDef),
    /// `static`
    Static(StaticDef),
    /// `struct`
    Struct(StructDef),
    /// `fn`
    Fn(FnDef),
}

/// One top-level item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// Item payload.
    pub kind: ItemKind,
    /// Span covering the whole item.
    pub span: Span,
}

impl Item {
    /// The declared name of the item.
    pub fn name(&self) -> &Ident {
        match &self.kind {
            ItemKind::Const(def) => &def.name,
            ItemKind::Static(def) => &def.name,
            ItemKind::Struct(def) => &def.name,
            ItemKind::Fn(def) => &def.name,
        }
    }
}

/// An `import "path";` declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Import {
    /// Import path exactly as written (unescaped bytes are guaranteed valid UTF-8 by the lexer's
    /// string handling; the loader treats it as an opaque name).
    pub path: String,
    /// Span of the declaration (from `import` through `;`).
    pub span: Span,
}

/// One parsed file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    /// Imports in source order (grammar: all imports precede items).
    pub imports: Vec<Import>,
    /// Items in source order.
    pub items: Vec<Item>,
}

/// One file inside a translation unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileUnit {
    /// Source file id in the [`crate::source::Sources`] map.
    pub file: FileId,
    /// Parsed contents.
    pub program: Program,
}

/// A whole translation unit: the root file plus every file reached by imports, in depth-first
/// load order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TranslationUnit {
    /// Files in deterministic depth-first load order.
    pub files: Vec<FileUnit>,
}

/// One statement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stmt {
    /// Statement payload.
    pub kind: StmtKind,
    /// Span covering the whole statement.
    pub span: Span,
}

/// A `{ ... }` block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// Statements in source order.
    pub stmts: Vec<Stmt>,
    /// Span from `{` through `}`.
    pub span: Span,
}

/// Payload of one statement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StmtKind {
    /// A nested block.
    Block(Block),
    /// `let` (`mutable == false`) or `var` (`mutable == true`).
    Local {
        /// `var` if true, `let` if false.
        mutable: bool,
        /// Binding name.
        name: Ident,
        /// Declared type.
        ty: TypeSyntax,
        /// Initializer (grammar requires one).
        value: Expr,
    },
    /// `if` statement.
    If {
        /// Condition expression.
        cond: Expr,
        /// Then block.
        then_block: Block,
        /// Optional `else` branch.
        else_branch: Option<ElseBranch>,
    },
    /// `while` statement.
    While {
        /// Condition expression.
        cond: Expr,
        /// Loop body.
        body: Block,
    },
    /// `for IDENT in lo..hi` statement.
    For {
        /// Loop variable (immutable copy).
        var: Ident,
        /// Inclusive lower bound expression.
        lo: Expr,
        /// Exclusive upper bound expression.
        hi: Expr,
        /// Loop body.
        body: Block,
    },
    /// `break;`
    Break,
    /// `continue;`
    Continue,
    /// `return;` or `return expr;`.
    Return(Option<Expr>),
    /// Assignment statement (`=`, `+=`, …).
    Assign {
        /// Assignment target.
        target: LValue,
        /// Operator.
        op: AssignOp,
        /// Right-hand side.
        value: Expr,
    },
    /// Expression statement.
    Expr(Expr),
}

/// The `else` arm of an `if` statement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ElseBranch {
    /// `else { ... }`
    Block(Block),
    /// `else if ...`
    If(Box<Stmt>),
}

/// An assignment target, derived from the parsed left-hand expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LValue {
    /// A plain name.
    Name(Ident),
    /// `*expr` (grammar: `'*' unary`).
    Deref {
        /// The dereferenced expression.
        expr: Expr,
        /// Span including the `*`.
        span: Span,
    },
    /// `base[index]`.
    Index {
        /// Indexed lvalue.
        base: Box<LValue>,
        /// Index expression.
        index: Expr,
        /// Span including the brackets.
        span: Span,
    },
    /// `base.field`.
    Field {
        /// Base lvalue.
        base: Box<LValue>,
        /// Field name.
        name: Ident,
        /// Span including the dot.
        span: Span,
    },
}

impl LValue {
    /// Span covering the whole lvalue.
    pub fn span(&self) -> Span {
        match self {
            LValue::Name(ident) => ident.span,
            LValue::Deref { span, .. } | LValue::Index { span, .. } | LValue::Field { span, .. } => {
                *span
            }
        }
    }
}

/// One expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expr {
    /// Expression payload.
    pub kind: ExprKind,
    /// Span covering the whole expression.
    pub span: Span,
}

/// Payload of one expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExprKind {
    /// Integer literal (value already parsed; base is not preserved).
    Int(u64),
    /// Character literal (one byte).
    Char(u8),
    /// String literal (raw bytes, escapes decoded).
    Str(Vec<u8>),
    /// `true` / `false`.
    Bool(bool),
    /// `null`.
    Null,
    /// A name: variable, parameter, function, const or static.
    Name(Ident),
    /// Prefix unary operator.
    Unary {
        /// Operator.
        op: UnOp,
        /// Operand.
        expr: Box<Expr>,
    },
    /// Binary operator.
    Binary {
        /// Operator.
        op: BinOp,
        /// Left operand.
        lhs: Box<Expr>,
        /// Right operand.
        rhs: Box<Expr>,
    },
    /// Function call.
    Call {
        /// Callee expression (a name for all v1 programs).
        callee: Box<Expr>,
        /// Arguments in source order.
        args: Vec<Expr>,
    },
    /// `base[index]`.
    Index {
        /// Indexed expression.
        base: Box<Expr>,
        /// Index expression.
        index: Box<Expr>,
    },
    /// `base.field`.
    Field {
        /// Base expression.
        base: Box<Expr>,
        /// Field name.
        name: Ident,
    },
    /// `expr as type`.
    Cast {
        /// Casted expression.
        expr: Box<Expr>,
        /// Target type.
        ty: TypeSyntax,
    },
    /// `sizeof(T)` — a grammar-level special form taking a type.
    SizeOf(TypeSyntax),
    /// `alignof(T)` — a grammar-level special form taking a type.
    AlignOf(TypeSyntax),
    /// `Name { field: expr, ... }`.
    StructLit {
        /// Struct name.
        name: Ident,
        /// Field initializers in source order.
        fields: Vec<FieldInit>,
    },
}

/// One field initializer inside a struct literal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldInit {
    /// Field name.
    pub name: Ident,
    /// Initializer expression.
    pub value: Expr,
}

/// Prefix unary operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    /// `-`
    Neg,
    /// `!`
    Not,
    /// `~`
    BitNot,
    /// `&`
    AddrOf,
    /// `*`
    Deref,
}

/// Binary operators, in precedence order (loosest first).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    /// `||`
    OrOr,
    /// `&&`
    AndAnd,
    /// `|`
    BitOr,
    /// `^`
    BitXor,
    /// `&`
    BitAnd,
    /// `==`
    Eq,
    /// `!=`
    Ne,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
    /// `<<`
    Shl,
    /// `>>`
    Shr,
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `%`
    Rem,
}

/// Assignment operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssignOp {
    /// `=`
    Assign,
    /// `+=`
    Add,
    /// `-=`
    Sub,
    /// `*=`
    Mul,
    /// `/=`
    Div,
    /// `%=`
    Rem,
    /// `&=`
    BitAnd,
    /// `|=`
    BitOr,
    /// `^=`
    BitXor,
    /// `<<=`
    Shl,
    /// `>>=`
    Shr,
}
