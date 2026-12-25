// ------------------------------------------------------------------------------
//
//     _  __    _    __  __ ____  _   _ ____
//    | |/ /   / \  |  \/  |  _ \| | | / ___|
//    | ' /   / _ \ | |\/| | |_) | | | \___ \
//    | . \  / ___ \| |  | |  __/| |_| |___) |
//    |_|\_\/_/   \_\_|  |_|_|    \___/|____/
//
//    Knowledge Academic Modular Platform for Universal Study
//
// ------------------------------------------------------------------------------
//
// This file is part of Kampus - https://github.com/didactika/kampus
//
// Kampus is free software: you can redistribute it and/or modify it under the terms of the
// GNU Affero General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// Kampus is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without
// even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License along with Kampus.
// If not, see <https://www.gnu.org/licenses/>.
//
// @package   tools/moodle2kampus
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The tree of a PHP file, as the converter reads it: smaller than the one of the parser, and of our own, so another
//! parser would change one file.

use super::DocBlock;

/// Where something is: its first line, from 1, and its bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    /// The first line.
    pub line: usize,
    /// The first byte.
    pub start: usize,
    /// The byte after the last.
    pub end: usize,
}

/// A name a file imports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Import {
    /// The name it is used by.
    pub alias: String,
    /// What it names, without the first separator.
    pub name: String,
}

/// A file.
#[derive(Debug, Clone, Default)]
pub struct PhpFile {
    /// The comment of the file, the first that is not a licence notice.
    pub doc: Option<DocBlock>,
    /// Its namespace, empty without one.
    pub namespace: String,
    /// The classes it imports.
    pub imports: Vec<Import>,
    /// The statements outside any declaration.
    pub statements: Vec<Stmt>,
    /// Its functions.
    pub functions: Vec<Function>,
    /// Its classes, interfaces, traits and enumerations.
    pub classes: Vec<ClassDecl>,
    /// The lines the parser did not understand.
    pub broken_lines: Vec<usize>,
}

/// A list of statements.
pub type Block = Vec<Stmt>;

/// A function or a method.
#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    /// Its name.
    pub name: String,
    /// Its documentation.
    pub doc: Option<DocBlock>,
    /// Its parameters.
    pub parameters: Vec<Parameter>,
    /// The type it says it answers.
    pub returns: Option<String>,
    /// Its statements; none for one without a body.
    pub body: Option<Block>,
    /// Who may call it.
    pub visibility: Visibility,
    /// Whether it belongs to the class and not to one of its objects.
    pub is_static: bool,
    /// Whether it has no body on purpose.
    pub is_abstract: bool,
    /// Whether no class that extends its own may have another one in its place.
    pub is_final: bool,
    /// Where it is, its documentation left out.
    pub span: Span,
}

/// Who may use a member of a class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Visibility {
    /// Everybody.
    #[default]
    Public,
    /// The class and those that extend it.
    Protected,
    /// The class.
    Private,
}

/// A parameter.
#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    /// Its name, without the dollar sign.
    pub name: String,
    /// The type it declares.
    pub ty: Option<String>,
    /// Its default.
    pub default: Option<Expr>,
    /// Whether it changes the variable of the caller.
    pub by_reference: bool,
    /// Whether it takes every argument left.
    pub variadic: bool,
    /// Who may read the property it becomes, for those of a constructor that become one.
    pub promoted: Option<Visibility>,
}

/// The kinds of class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClassKind {
    /// A class.
    Class,
    /// An interface.
    Interface,
    /// A trait.
    Trait,
    /// An enumeration.
    Enum,
}

/// A class, an interface, a trait or an enumeration.
#[derive(Debug, Clone, PartialEq)]
pub struct ClassDecl {
    /// What it is.
    pub kind: ClassKind,
    /// Its name, without the namespace.
    pub name: String,
    /// Its whole name.
    pub full_name: String,
    /// Its documentation.
    pub doc: Option<DocBlock>,
    /// The class it extends.
    pub extends: Option<String>,
    /// The interfaces it implements, or those an interface extends.
    pub implements: Vec<String>,
    /// The traits it uses.
    pub traits: Vec<String>,
    /// Its constants, and the cases of an enumeration.
    pub constants: Vec<Constant>,
    /// Its properties, the promoted ones of its constructor included.
    pub properties: Vec<Property>,
    /// Its methods.
    pub methods: Vec<Function>,
    /// Whether it only serves to be extended.
    pub is_abstract: bool,
    /// Where it is.
    pub span: Span,
}

/// A constant of a class.
#[derive(Debug, Clone, PartialEq)]
pub struct Constant {
    /// Its name.
    pub name: String,
    /// Its documentation.
    pub doc: Option<DocBlock>,
    /// Its value; none for a case without one.
    pub value: Option<Expr>,
}

/// A property of a class.
#[derive(Debug, Clone, PartialEq)]
pub struct Property {
    /// Its name, without the dollar sign.
    pub name: String,
    /// Its documentation.
    pub doc: Option<DocBlock>,
    /// The type it declares.
    pub ty: Option<String>,
    /// Its default.
    pub default: Option<Expr>,
    /// Who may read it.
    pub visibility: Visibility,
    /// Whether it belongs to the class.
    pub is_static: bool,
}

/// A statement.
#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    /// What it does.
    pub kind: StmtKind,
    /// Where it is.
    pub span: Span,
}

/// The kinds of statement.
#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    /// An expression.
    Expr(Expr),
    /// Writes values in the page.
    Echo(Vec<Expr>),
    /// Leaves the function.
    Return(Option<Expr>),
    /// Runs one of several blocks.
    If(If),
    /// Runs a block for each element: what it goes through, the key, the value and the block.
    Foreach(Expr, Option<Expr>, Expr, Block),
    /// Repeats a block while a condition holds; the flag says that the block runs first.
    While(Expr, Block, bool),
    /// Repeats a block: before it, the condition, after each turn, and the block.
    For(Vec<Expr>, Vec<Expr>, Vec<Expr>, Block),
    /// Chooses among values: the subject, and each case with its value, none for the default.
    Switch(Expr, Vec<(Option<Expr>, Block)>),
    /// Runs a block and what follows its failures: each with the types it takes, its variable and its block.
    Try(Block, Vec<(Vec<String>, Option<String>, Block)>, Option<Block>),
    /// Brings variables of the whole program.
    Global(Vec<String>),
    /// Variables kept between calls.
    Static(Vec<(String, Option<Expr>)>),
    /// Forgets variables or elements.
    Unset(Vec<Expr>),
    /// Leaves a loop or a case.
    Break,
    /// Goes to the next turn of a loop.
    Continue,
    /// Defines constants.
    Const(Vec<(String, Expr)>),
    /// Several statements together.
    Block(Block),
    /// Text outside the code.
    Page(String),
    /// Nothing.
    Nothing,
    /// Something the converter does not read, by the name its parser gives it.
    Unknown(String),
}

/// A choice.
#[derive(Debug, Clone, PartialEq)]
pub struct If {
    /// Each condition with its block.
    pub branches: Vec<(Expr, Block)>,
    /// What runs when none holds.
    pub otherwise: Option<Block>,
}

/// An expression.
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    /// What it is.
    pub kind: ExprKind,
    /// Where it is.
    pub span: Span,
}

/// An argument of a call.
#[derive(Debug, Clone, PartialEq)]
pub struct Argument {
    /// The parameter it names, when it does.
    pub name: Option<String>,
    /// Its value.
    pub value: Expr,
    /// Whether its elements are the arguments.
    pub spread: bool,
}

/// An element of an array.
#[derive(Debug, Clone, PartialEq)]
pub struct ArrayItem {
    /// Its key.
    pub key: Option<Expr>,
    /// Its value.
    pub value: Expr,
    /// Whether its elements are added.
    pub spread: bool,
}

/// A piece of a text with values inside.
#[derive(Debug, Clone, PartialEq)]
pub enum Part {
    /// Fixed text.
    Text(String),
    /// A value.
    Value(Expr),
}

/// A function without a name.
#[derive(Debug, Clone, PartialEq)]
pub struct Closure {
    /// Its parameters.
    pub parameters: Vec<Parameter>,
    /// Its statements.
    pub body: Block,
}

/// The operator of an assignment that makes a variable another name of something.
pub const SHARES: &str = "=&";

/// The kinds of expression.
#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    /// Nothing.
    Null,
    /// A boolean.
    Bool(bool),
    /// A whole number.
    Int(i64),
    /// A number, as written.
    Float(String),
    /// A text.
    Text(String),
    /// A text with values inside.
    Template(Vec<Part>),
    /// A variable, without the dollar sign.
    Var(String),
    /// A list or a map.
    Array(Vec<ArrayItem>),
    /// A constant.
    Const(String),
    /// A constant of a class; `class` is its name.
    ClassConst(String, String),
    /// A property of an object.
    Property(Box<Expr>, String),
    /// A property of a class.
    StaticProperty(String, String),
    /// An element; none when one is added.
    Index(Box<Expr>, Option<Box<Expr>>),
    /// A call of a function by its name.
    Call(String, Vec<Argument>),
    /// A call of what an expression holds.
    CallValue(Box<Expr>, Vec<Argument>),
    /// A call of a method.
    MethodCall(Box<Expr>, String, Vec<Argument>),
    /// A call of a method of a class.
    StaticCall(String, String, Vec<Argument>),
    /// A new object.
    New(String, Vec<Argument>),
    /// An operation of two values.
    Binary(String, Box<Expr>, Box<Expr>),
    /// An operation of one value.
    Unary(String, Box<Expr>),
    /// Gives a value to something, with the operation of a compound one.
    Assign(Box<Expr>, Option<String>, Box<Expr>),
    /// Adds or takes one.
    Step(Box<Expr>, String),
    /// Chooses one of two values; without the first, the condition is it.
    Ternary(Box<Expr>, Option<Box<Expr>>, Box<Expr>),
    /// Chooses among values: the subject, each arm with what it takes, and nothing for the default.
    Match(Box<Expr>, Vec<(Vec<Expr>, Expr)>),
    /// Changes the type.
    Cast(String, Box<Expr>),
    /// A function without a name.
    Closure(Closure),
    /// Raises a failure.
    Throw(Box<Expr>),
    /// Brings another file.
    Include(Box<Expr>),
    /// Something the converter does not read, by the name its parser gives it, with the expressions inside.
    Unknown(String, Vec<Expr>),
}
