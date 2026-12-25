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

//! From the tree of the parser to the tree of the converter.

use tree_sitter::{Node, Parser};

use super::text::{double_quoted, integer, single_quoted};
use super::{
    Argument, ArrayItem, Block, ClassDecl, ClassKind, Closure, Constant, DocBlock, Expr, ExprKind, Function,
    If, Import, Parameter, Part, PhpFile, Property, SHARES, Span, Stmt, StmtKind, Visibility,
};

/// How deep the code of a file may nest before the rest is left unread.
const DEPTH: usize = 400;

/// What a comment is, for the parser.
const COMMENT: &str = "comment";

/// Reads a file.
pub(super) fn file(text: &str) -> PhpFile {
    let mut parser = Parser::new();
    let language = tree_sitter_php::LANGUAGE_PHP.into();
    let tree = parser
        .set_language(&language)
        .ok()
        .and_then(|()| parser.parse(text, None));
    let Some(tree) = tree else {
        return PhpFile {
            broken_lines: vec![1],
            ..PhpFile::default()
        };
    };
    let root = tree.root_node();
    let mut lower = Lower {
        text,
        file: PhpFile::default(),
        depth: 0,
    };
    lower.names(root);
    lower.file.doc = lower.file_doc(root);
    lower.file.statements = lower.block(root);
    lower.broken(root);
    lower.file
}

/// The named children of a node, comments left out.
fn children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .filter(|n| n.kind() != COMMENT)
        .collect()
}

/// The first named child of one of some kinds.
fn child_of<'t>(node: Node<'t>, kinds: &[&str]) -> Option<Node<'t>> {
    children(node).into_iter().find(|n| kinds.contains(&n.kind()))
}

/// Where a node is.
fn span(node: Node<'_>) -> Span {
    Span {
        line: node.start_position().row + 1,
        start: node.start_byte(),
        end: node.end_byte(),
    }
}

/// What is read of a file, while it is read.
struct Lower<'t> {
    /// Its text.
    text: &'t str,
    /// What was read.
    file: PhpFile,
    /// How deep the reading is.
    depth: usize,
}

impl Lower<'_> {
    /// The text of a node.
    fn of(&self, node: Node<'_>) -> &str {
        self.text.get(node.byte_range()).unwrap_or("")
    }

    /// Notes the lines the parser did not understand.
    fn broken(&mut self, node: Node<'_>) {
        if !node.has_error() {
            return;
        }
        let mut pending = vec![node];
        while let Some(next) = pending.pop() {
            if next.is_error() || next.is_missing() {
                self.file.broken_lines.push(next.start_position().row + 1);
                continue;
            }
            let mut cursor = next.walk();
            pending.extend(next.children(&mut cursor).filter(tree_sitter::Node::has_error));
        }
        self.file.broken_lines.sort_unstable();
        self.file.broken_lines.dedup();
    }

    /// Reads the namespace and what the file imports, before anything that names a class.
    fn names(&mut self, node: Node<'_>) {
        for child in children(node) {
            match child.kind() {
                "namespace_definition" => {
                    if let Some(name) = child.child_by_field_name("name") {
                        self.file.namespace = self.of(name).trim_matches('\\').to_owned();
                    }
                    if let Some(body) = child.child_by_field_name("body") {
                        self.names(body);
                    }
                }
                "namespace_use_declaration" if child.child_by_field_name("type").is_none() => {
                    self.imports(child);
                }
                _ => {}
            }
        }
    }

    /// Reads one declaration of imports.
    fn imports(&mut self, node: Node<'_>) {
        let prefix = child_of(node, &["namespace_name"]).map(|n| self.of(n).trim_matches('\\').to_owned());
        let group = node.child_by_field_name("body").unwrap_or(node);
        for clause in children(group) {
            if clause.kind() != "namespace_use_clause" || clause.child_by_field_name("type").is_some() {
                continue;
            }
            let alias = clause.child_by_field_name("alias");
            let Some(named) = children(clause).into_iter().find(|n| Some(*n) != alias) else {
                continue;
            };
            let mut name = self.of(named).trim_matches('\\').to_owned();
            if let Some(prefix) = &prefix {
                name = format!("{prefix}\\{name}");
            }
            let alias = alias.map_or_else(
                || name.rsplit('\\').next().unwrap_or(&name).to_owned(),
                |a| self.of(a).to_owned(),
            );
            self.file.imports.push(Import { alias, name });
        }
    }

    /// The whole name of a class as a file writes it.
    fn class_name(&self, written: &str) -> String {
        let written = written.trim();
        if ["self", "static", "parent"].contains(&written.to_ascii_lowercase().as_str()) {
            return written.to_ascii_lowercase();
        }
        if let Some(whole) = written.strip_prefix('\\') {
            return whole.to_owned();
        }
        if let Some(relative) = written.strip_prefix("namespace\\") {
            return self.in_namespace(relative);
        }
        let (first, rest) = written
            .split_once('\\')
            .map_or((written, None), |(first, rest)| (first, Some(rest)));
        let imported = self
            .file
            .imports
            .iter()
            .find(|i| i.alias.eq_ignore_ascii_case(first));
        match (imported, rest) {
            (Some(import), Some(rest)) => format!("{}\\{rest}", import.name),
            (Some(import), None) => import.name.clone(),
            (None, _) => self.in_namespace(written),
        }
    }

    /// A name inside the namespace of the file.
    fn in_namespace(&self, name: &str) -> String {
        if self.file.namespace.is_empty() {
            name.to_owned()
        } else {
            format!("{}\\{name}", self.file.namespace)
        }
    }

    /// A type as it is written, with its classes resolved.
    fn type_text(&self, node: Node<'_>) -> String {
        match node.kind() {
            "named_type" => {
                let written = self.of(node);
                if matches!(
                    written.to_ascii_lowercase().as_str(),
                    "self" | "static" | "stdclass"
                ) {
                    written.trim_start_matches('\\').to_owned()
                } else {
                    self.class_name(written)
                }
            }
            "optional_type" => children(node)
                .first()
                .map_or_else(String::new, |n| format!("?{}", self.type_text(*n))),
            "union_type" => children(node)
                .iter()
                .map(|n| self.type_text(*n))
                .collect::<Vec<_>>()
                .join("|"),
            _ => self.of(node).to_owned(),
        }
    }

    /// The documentation right before a node.
    fn doc(&self, node: Node<'_>) -> Option<DocBlock> {
        let mut before = node.prev_sibling();
        while let Some(sibling) = before {
            if sibling.kind() != COMMENT {
                return None;
            }
            if let Some(doc) = DocBlock::parse(self.of(sibling)) {
                return Some(doc);
            }
            before = sibling.prev_sibling();
        }
        None
    }

    /// The documentation of the file: its first documentation comment.
    fn file_doc(&self, root: Node<'_>) -> Option<DocBlock> {
        let mut cursor = root.walk();
        root.named_children(&mut cursor)
            .filter(|n| n.kind() == COMMENT)
            .find_map(|n| DocBlock::parse(self.of(n)))
    }

    /// The statements of a node.
    fn block(&mut self, node: Node<'_>) -> Block {
        children(node)
            .into_iter()
            .filter_map(|child| self.statement(child))
            .collect()
    }

    /// The statements of a node that may be one of them or a block.
    fn body(&mut self, node: Option<Node<'_>>) -> Block {
        match node {
            Some(node) if matches!(node.kind(), "compound_statement" | "colon_block") => self.block(node),
            Some(node) => self.statement(node).into_iter().collect(),
            None => Block::new(),
        }
    }

    /// A statement; declarations go to the file and leave nothing here.
    fn statement(&mut self, node: Node<'_>) -> Option<Stmt> {
        if self.depth >= DEPTH {
            return Some(Stmt {
                kind: StmtKind::Unknown("nesting".to_owned()),
                span: span(node),
            });
        }
        self.depth += 1;
        let kind = self.statement_kind(node);
        self.depth -= 1;
        kind.map(|kind| Stmt {
            kind,
            span: span(node),
        })
    }

    /// What a statement does.
    fn statement_kind(&mut self, node: Node<'_>) -> Option<StmtKind> {
        Some(match node.kind() {
            "php_tag"
            | "php_end_tag"
            | "namespace_use_declaration"
            | "declare_statement"
            | "empty_statement" => return None,
            "namespace_definition" => {
                let body = node.child_by_field_name("body")?;
                StmtKind::Block(self.block(body))
            }
            "function_definition" => {
                let function = self.function(node);
                self.file.functions.push(function);
                return None;
            }
            "class_declaration" | "interface_declaration" | "trait_declaration" | "enum_declaration" => {
                let class = self.class(node);
                self.file.classes.push(class);
                return None;
            }
            "text" | "text_interpolation" => StmtKind::Page(self.of(node).to_owned()),
            "expression_statement" => {
                let inner = children(node).into_iter().next()?;
                StmtKind::Expr(self.expression(inner))
            }
            "echo_statement" => StmtKind::Echo(self.sequence(node)),
            "return_statement" => {
                StmtKind::Return(children(node).into_iter().next().map(|n| self.expression(n)))
            }
            "if_statement" => StmtKind::If(self.choice(node)),
            "foreach_statement" => self.foreach(node),
            "while_statement" | "do_statement" => {
                let condition = self.field(node, "condition");
                let block = self.body(node.child_by_field_name("body"));
                StmtKind::While(condition, block, node.kind() == "do_statement")
            }
            "for_statement" => {
                let list = |lower: &mut Self, name: &str| {
                    node.child_by_field_name(name)
                        .map_or_else(Vec::new, |n| lower.sequence_of(n))
                };
                let before = list(self, "initialize");
                let condition = list(self, "condition");
                let after = list(self, "update");
                let block = self.body(node.child_by_field_name("body"));
                StmtKind::For(before, condition, after, block)
            }
            "switch_statement" => self.switch(node),
            "try_statement" => self.attempt(node),
            "global_declaration" => StmtKind::Global(
                children(node)
                    .iter()
                    .map(|n| self.of(*n).trim_start_matches('$').to_owned())
                    .collect(),
            ),
            "function_static_declaration" => {
                let variables = children(node)
                    .into_iter()
                    .map(|n| {
                        let value = n.child_by_field_name("value").map(|v| self.expression(v));
                        (self.variable_of(n, "name"), value)
                    })
                    .collect();
                StmtKind::Static(variables)
            }
            "unset_statement" => {
                StmtKind::Unset(children(node).into_iter().map(|n| self.expression(n)).collect())
            }
            "break_statement" | "continue_statement"
                if children(node).first().is_some_and(|level| self.of(*level) != "1") =>
            {
                StmtKind::Unknown(node.kind().to_owned())
            }
            "break_statement" => StmtKind::Break,
            "continue_statement" => StmtKind::Continue,
            "const_declaration" => StmtKind::Const(
                self.constants(node)
                    .into_iter()
                    .filter_map(|c| c.value.map(|value| (c.name, value)))
                    .collect(),
            ),
            "compound_statement" => StmtKind::Block(self.block(node)),
            "exit_statement" => {
                let arguments = children(node).into_iter().map(|n| self.argument(n)).collect();
                StmtKind::Expr(Expr {
                    kind: ExprKind::Call("exit".to_owned(), arguments),
                    span: span(node),
                })
            }
            other => StmtKind::Unknown(other.to_owned()),
        })
    }

    /// The expressions of a node, those of a sequence one by one.
    fn sequence(&mut self, node: Node<'_>) -> Vec<Expr> {
        children(node)
            .into_iter()
            .flat_map(|n| self.sequence_of(n))
            .collect()
    }

    /// The expressions of a node that may be a sequence.
    fn sequence_of(&mut self, node: Node<'_>) -> Vec<Expr> {
        if node.kind() == "sequence_expression" {
            self.sequence(node)
        } else {
            vec![self.expression(node)]
        }
    }

    /// A choice.
    fn choice(&mut self, node: Node<'_>) -> If {
        let mut choice = If {
            branches: vec![(
                self.field(node, "condition"),
                self.body(node.child_by_field_name("body")),
            )],
            otherwise: None,
        };
        let mut cursor = node.walk();
        let alternatives: Vec<_> = node.children_by_field_name("alternative", &mut cursor).collect();
        for alternative in alternatives {
            let block = self.body(alternative.child_by_field_name("body"));
            if alternative.kind() == "else_if_clause" {
                let condition = self.field(alternative, "condition");
                choice.branches.push((condition, block));
            } else if let [
                Stmt {
                    kind: StmtKind::If(nested),
                    ..
                },
            ] = block.as_slice()
            {
                choice.branches.extend(nested.branches.iter().cloned());
                choice.otherwise.clone_from(&nested.otherwise);
            } else {
                choice.otherwise = Some(block);
            }
        }
        choice
    }

    /// A loop over the elements of something.
    fn foreach(&mut self, node: Node<'_>) -> StmtKind {
        let body = node.child_by_field_name("body");
        let mut parts = children(node).into_iter().filter(|n| Some(*n) != body);
        let subject = parts.next().map(|n| self.expression(n));
        let (key, value) = match parts.next() {
            Some(pair) if pair.kind() == "pair" => {
                let inside = children(pair);
                (
                    inside.first().map(|n| self.expression(*n)),
                    inside.get(1).map(|n| self.expression(*n)),
                )
            }
            Some(value) => (None, Some(self.expression(value))),
            None => (None, None),
        };
        let block = self.body(body);
        match (subject, value) {
            (Some(subject), Some(value)) => StmtKind::Foreach(subject, key, value, block),
            _ => StmtKind::Unknown("foreach_statement".to_owned()),
        }
    }

    /// A choice among values.
    fn switch(&mut self, node: Node<'_>) -> StmtKind {
        let subject = self.field(node, "condition");
        let mut cases = Vec::new();
        for case in node.child_by_field_name("body").map_or_default(children) {
            let value = case.child_by_field_name("value");
            let block = children(case)
                .into_iter()
                .filter(|n| Some(*n) != value)
                .filter_map(|n| self.statement(n))
                .collect();
            cases.push((value.map(|v| self.expression(v)), block));
        }
        StmtKind::Switch(subject, cases)
    }

    /// A block with what follows its failures.
    fn attempt(&mut self, node: Node<'_>) -> StmtKind {
        let block = self.body(node.child_by_field_name("body"));
        let mut catches = Vec::new();
        let mut finally = None;
        for clause in children(node) {
            let inside = clause.child_by_field_name("body");
            match clause.kind() {
                "catch_clause" => {
                    let types = clause
                        .child_by_field_name("type")
                        .map_or_default(children)
                        .into_iter()
                        .map(|n| self.type_text(n))
                        .collect();
                    let variable = clause
                        .child_by_field_name("name")
                        .map(|n| self.of(n).trim_start_matches('$').to_owned());
                    catches.push((types, variable, self.body(inside)));
                }
                "finally_clause" => finally = Some(self.body(inside)),
                _ => {}
            }
        }
        StmtKind::Try(block, catches, finally)
    }

    /// A function or a method.
    fn function(&mut self, node: Node<'_>) -> Function {
        let (visibility, is_static, is_abstract) = self.modifiers(node);
        Function {
            name: node
                .child_by_field_name("name")
                .map_or_default(|n| self.of(n).to_owned()),
            doc: self.doc(node),
            parameters: self.parameters(node.child_by_field_name("parameters")),
            returns: node.child_by_field_name("return_type").map(|n| self.type_text(n)),
            body: node.child_by_field_name("body").map(|n| self.block(n)),
            visibility,
            is_static,
            is_abstract,
            is_final: child_of(node, &["final_modifier"]).is_some(),
            span: span(node),
        }
    }

    /// Who may use a member, whether it is of the class, and whether it has no body on purpose.
    fn modifiers(&self, node: Node<'_>) -> (Visibility, bool, bool) {
        let mut found = (Visibility::Public, false, false);
        for child in children(node) {
            match child.kind() {
                "visibility_modifier" => found.0 = self.visibility(child),
                "static_modifier" => found.1 = true,
                "abstract_modifier" => found.2 = true,
                _ => {}
            }
        }
        found
    }

    /// Who may use a member.
    fn visibility(&self, node: Node<'_>) -> Visibility {
        let written = self.of(node).to_ascii_lowercase();
        if written.starts_with("private") {
            Visibility::Private
        } else if written.starts_with("protected") {
            Visibility::Protected
        } else {
            Visibility::Public
        }
    }

    /// The parameters of a function.
    fn parameters(&mut self, node: Option<Node<'_>>) -> Vec<Parameter> {
        node.map_or_default(children)
            .into_iter()
            .map(|n| Parameter {
                name: self
                    .variable_of(n, "name")
                    .trim_start_matches(['&', '$'])
                    .to_owned(),
                ty: n.child_by_field_name("type").map(|t| self.type_text(t)),
                default: n.child_by_field_name("default_value").map(|d| self.expression(d)),
                by_reference: n.child_by_field_name("reference_modifier").is_some(),
                variadic: n.kind() == "variadic_parameter",
                promoted: (n.kind() == "property_promotion_parameter").then(|| {
                    n.child_by_field_name("visibility")
                        .map_or(Visibility::Public, |v| self.visibility(v))
                }),
            })
            .collect()
    }

    /// The name of a variable in a field, without its dollar sign.
    fn variable_of(&self, node: Node<'_>, field: &str) -> String {
        node.child_by_field_name(field)
            .map_or_default(|n| self.of(n).trim_start_matches('$').to_owned())
    }

    /// A class, an interface, a trait or an enumeration.
    fn class(&mut self, node: Node<'_>) -> ClassDecl {
        let name = node
            .child_by_field_name("name")
            .map_or_default(|n| self.of(n).to_owned());
        let kind = match node.kind() {
            "interface_declaration" => ClassKind::Interface,
            "trait_declaration" => ClassKind::Trait,
            "enum_declaration" => ClassKind::Enum,
            _ => ClassKind::Class,
        };
        let named = |lower: &Self, clause: &str| -> Vec<String> {
            child_of(node, &[clause])
                .map_or_default(children)
                .into_iter()
                .map(|n| lower.class_name(lower.of(n)))
                .collect()
        };
        let mut extends = named(self, "base_clause");
        let mut implements = named(self, "class_interface_clause");
        if kind == ClassKind::Interface {
            implements.append(&mut extends);
        }
        let mut class = ClassDecl {
            kind,
            full_name: self.in_namespace(&name),
            name,
            doc: self.doc(node),
            extends: extends.into_iter().next(),
            implements,
            traits: Vec::new(),
            constants: Vec::new(),
            properties: Vec::new(),
            methods: Vec::new(),
            is_abstract: child_of(node, &["abstract_modifier"]).is_some(),
            span: span(node),
        };
        for member in node.child_by_field_name("body").map_or_default(children) {
            self.member(member, &mut class);
        }
        class
    }

    /// Adds a member to its class.
    fn member(&mut self, node: Node<'_>, class: &mut ClassDecl) {
        match node.kind() {
            "method_declaration" => {
                let method = self.function(node);
                for parameter in &method.parameters {
                    if let Some(visibility) = parameter.promoted {
                        class.properties.push(Property {
                            name: parameter.name.clone(),
                            doc: None,
                            ty: parameter.ty.clone(),
                            default: None,
                            visibility,
                            is_static: false,
                        });
                    }
                }
                class.methods.push(method);
            }
            "property_declaration" => {
                let (visibility, is_static, _) = self.modifiers(node);
                let ty = node.child_by_field_name("type").map(|t| self.type_text(t));
                let doc = self.doc(node);
                for element in children(node) {
                    if element.kind() == "property_element" {
                        class.properties.push(Property {
                            name: self.variable_of(element, "name"),
                            doc: doc.clone(),
                            ty: ty.clone(),
                            default: element
                                .child_by_field_name("default_value")
                                .map(|d| self.expression(d)),
                            visibility,
                            is_static,
                        });
                    }
                }
            }
            "const_declaration" => {
                let constants = self.constants(node);
                class.constants.extend(constants);
            }
            "enum_case" => {
                let value = node.child_by_field_name("value").map(|v| self.expression(v));
                class.constants.push(Constant {
                    name: node
                        .child_by_field_name("name")
                        .map_or_default(|n| self.of(n).to_owned()),
                    doc: self.doc(node),
                    value,
                });
            }
            "use_declaration" => {
                for name in children(node) {
                    if name.kind() != "use_list" {
                        class.traits.push(self.class_name(self.of(name)));
                    }
                }
            }
            _ => {}
        }
    }

    /// The constants of a declaration.
    fn constants(&mut self, node: Node<'_>) -> Vec<Constant> {
        let doc = self.doc(node);
        children(node)
            .into_iter()
            .filter(|n| n.kind() == "const_element")
            .map(|element| {
                let inside = children(element);
                Constant {
                    name: inside.first().map_or_default(|n| self.of(*n).to_owned()),
                    doc: doc.clone(),
                    value: inside.get(1).map(|n| self.expression(*n)),
                }
            })
            .collect()
    }

    /// The expression of a field; nothing when it is not there.
    fn field(&mut self, node: Node<'_>, name: &str) -> Expr {
        node.child_by_field_name(name).map_or(
            Expr {
                kind: ExprKind::Null,
                span: span(node),
            },
            |n| self.expression(n),
        )
    }

    /// An expression.
    fn expression(&mut self, node: Node<'_>) -> Expr {
        let mut node = node;
        while matches!(
            node.kind(),
            "parenthesized_expression" | "error_suppression_expression"
        ) {
            let Some(inner) = children(node).into_iter().next() else {
                break;
            };
            node = inner;
        }
        if self.depth >= DEPTH {
            return Expr {
                kind: ExprKind::Unknown("nesting".to_owned(), Vec::new()),
                span: span(node),
            };
        }
        self.depth += 1;
        let kind = self.expression_kind(node);
        self.depth -= 1;
        Expr {
            kind,
            span: span(node),
        }
    }

    /// What an expression is.
    fn expression_kind(&mut self, node: Node<'_>) -> ExprKind {
        match node.kind() {
            "null" => ExprKind::Null,
            "boolean" => ExprKind::Bool(self.of(node).eq_ignore_ascii_case("true")),
            "integer" => integer(self.of(node))
                .map_or_else(|| ExprKind::Float(self.of(node).to_owned()), ExprKind::Int),
            "float" => ExprKind::Float(self.of(node).replace('_', "")),
            "string" => ExprKind::Text(single_quoted(self.of(node))),
            "nowdoc" => ExprKind::Text(
                node.child_by_field_name("value")
                    .map_or_default(|v| self.of(v).trim_start_matches('\n').to_owned()),
            ),
            "encapsed_string" => self.template(node),
            "heredoc" => match node.child_by_field_name("value") {
                Some(value) => self.template(value),
                None => ExprKind::Text(String::new()),
            },
            "variable_name" => ExprKind::Var(self.of(node).trim_start_matches('$').to_owned()),
            "name" | "qualified_name" | "relative_name" => {
                ExprKind::Const(self.of(node).trim_start_matches('\\').to_owned())
            }
            "array_creation_expression" | "list_literal" => ExprKind::Array(self.items(node)),
            "arrow_function" | "anonymous_function" => self.closure(node),
            "match_expression" => self.matching(node),
            "require_expression"
            | "require_once_expression"
            | "include_expression"
            | "include_once_expression" => match children(node).into_iter().next() {
                Some(path) => ExprKind::Include(Box::new(self.expression(path))),
                None => ExprKind::Null,
            },
            "throw_expression" => match children(node).into_iter().next() {
                Some(value) => ExprKind::Throw(Box::new(self.expression(value))),
                None => ExprKind::Null,
            },
            "function_call_expression"
            | "member_call_expression"
            | "nullsafe_member_call_expression"
            | "scoped_call_expression"
            | "object_creation_expression" => self.call(node),
            "class_constant_access_expression"
            | "member_access_expression"
            | "nullsafe_member_access_expression"
            | "scoped_property_access_expression"
            | "subscript_expression" => self.access(node),
            _ => self.operation(node),
        }
    }

    /// An operation: of two values, of one, an assignment or a choice.
    fn operation(&mut self, node: Node<'_>) -> ExprKind {
        let operator = node
            .child_by_field_name("operator")
            .map_or_default(|n| self.of(n).to_ascii_lowercase());
        match node.kind() {
            "binary_expression" => {
                let left = self.field(node, "left");
                let named = node
                    .child_by_field_name("right")
                    .filter(|_| operator == "instanceof")
                    .and_then(|n| self.fixed_class(n));
                let mut right = self.field(node, "right");
                if let Some(class) = named {
                    right.kind = ExprKind::Const(class);
                }
                let operator = match operator.as_str() {
                    "and" => "&&".to_owned(),
                    "or" => "||".to_owned(),
                    "<>" => "!=".to_owned(),
                    _ => operator,
                };
                ExprKind::Binary(operator, Box::new(left), Box::new(right))
            }
            "unary_op_expression" => {
                let inner = match node.child_by_field_name("argument") {
                    Some(argument) => self.expression(argument),
                    None => match children(node).into_iter().last() {
                        Some(child) => self.expression(child),
                        None => return ExprKind::Null,
                    },
                };
                let operator = if operator.is_empty() {
                    self.of(node).chars().take(1).collect()
                } else {
                    operator
                };
                match (operator.as_str(), &inner.kind) {
                    ("-", ExprKind::Int(value)) => ExprKind::Int(value.wrapping_neg()),
                    ("-", ExprKind::Float(value)) => ExprKind::Float(format!("-{value}")),
                    _ => ExprKind::Unary(operator, Box::new(inner)),
                }
            }
            "assignment_expression" | "reference_assignment_expression" => {
                let left = self.field(node, "left");
                let right = self.field(node, "right");
                let shares = node.kind() == "reference_assignment_expression";
                ExprKind::Assign(Box::new(left), shares.then(|| SHARES.to_owned()), Box::new(right))
            }
            "augmented_assignment_expression" => {
                let left = self.field(node, "left");
                let right = self.field(node, "right");
                let operator = operator.trim_end_matches('=').to_owned();
                ExprKind::Assign(Box::new(left), Some(operator), Box::new(right))
            }
            "update_expression" => ExprKind::Step(Box::new(self.field(node, "argument")), operator),
            "conditional_expression" => {
                let condition = self.field(node, "condition");
                let then = node
                    .child_by_field_name("body")
                    .map(|n| Box::new(self.expression(n)));
                let otherwise = self.field(node, "alternative");
                ExprKind::Ternary(Box::new(condition), then, Box::new(otherwise))
            }
            "cast_expression" => {
                let to = node
                    .child_by_field_name("type")
                    .map_or_default(|n| self.of(n).to_ascii_lowercase());
                let to = match to.trim() {
                    "integer" => "int",
                    "boolean" => "bool",
                    "double" | "real" => "float",
                    other => other,
                }
                .to_owned();
                ExprKind::Cast(to, Box::new(self.field(node, "value")))
            }
            other => {
                let inside = children(node)
                    .into_iter()
                    .filter(|n| !matches!(n.kind(), "string_content" | "escape_sequence" | "anonymous_class"))
                    .map(|n| self.expression(n))
                    .collect();
                ExprKind::Unknown(other.to_owned(), inside)
            }
        }
    }

    /// A text with values inside; a fixed text when it has none.
    fn template(&mut self, node: Node<'_>) -> ExprKind {
        let mut parts: Vec<Part> = Vec::new();
        for child in children(node) {
            match child.kind() {
                "string_content" => {
                    let text = self.of(child).to_owned();
                    push_text(&mut parts, &text);
                }
                "escape_sequence" => {
                    let text = double_quoted(self.of(child));
                    push_text(&mut parts, &text);
                }
                _ => {
                    let value = self.expression(child);
                    parts.push(Part::Value(value));
                }
            }
        }
        match parts.as_slice() {
            [] => ExprKind::Text(String::new()),
            [Part::Text(text)] => ExprKind::Text(text.clone()),
            _ => ExprKind::Template(parts),
        }
    }

    /// The elements of an array.
    fn items(&mut self, node: Node<'_>) -> Vec<ArrayItem> {
        children(node)
            .into_iter()
            .map(|element| {
                if element.kind() != "array_element_initializer" {
                    return ArrayItem {
                        key: None,
                        value: self.expression(element),
                        spread: false,
                    };
                }
                let inside = children(element);
                match inside.as_slice() {
                    [key, value] => ArrayItem {
                        key: Some(self.expression(*key)),
                        value: self.expression(*value),
                        spread: false,
                    },
                    [value] if value.kind() == "variadic_unpacking" => ArrayItem {
                        key: None,
                        value: children(*value).first().map_or(
                            Expr {
                                kind: ExprKind::Null,
                                span: span(*value),
                            },
                            |n| self.expression(*n),
                        ),
                        spread: true,
                    },
                    [value, ..] => ArrayItem {
                        key: None,
                        value: self.expression(*value),
                        spread: false,
                    },
                    [] => ArrayItem {
                        key: None,
                        value: Expr {
                            kind: ExprKind::Null,
                            span: span(element),
                        },
                        spread: false,
                    },
                }
            })
            .collect()
    }

    /// A function without a name.
    fn closure(&mut self, node: Node<'_>) -> ExprKind {
        let parameters = self.parameters(node.child_by_field_name("parameters"));
        let body = match node.child_by_field_name("body") {
            Some(body) if body.kind() == "compound_statement" => self.block(body),
            Some(body) => vec![Stmt {
                span: span(body),
                kind: StmtKind::Return(Some(self.expression(body))),
            }],
            None => Block::new(),
        };
        ExprKind::Closure(Closure { parameters, body })
    }

    /// A choice among values that is a value.
    fn matching(&mut self, node: Node<'_>) -> ExprKind {
        let subject = self.field(node, "condition");
        let mut arms = Vec::new();
        for arm in node.child_by_field_name("body").map_or_default(children) {
            let taken = arm
                .child_by_field_name("conditional_expressions")
                .map_or_default(children)
                .into_iter()
                .map(|n| self.expression(n))
                .collect();
            let value = self.field(arm, "return_expression");
            arms.push((taken, value));
        }
        ExprKind::Match(Box::new(subject), arms)
    }

    /// The arguments of a call.
    fn arguments(&mut self, node: Option<Node<'_>>) -> Vec<Argument> {
        node.map_or_default(children)
            .into_iter()
            .map(|n| self.argument(n))
            .collect()
    }

    /// An argument.
    fn argument(&mut self, node: Node<'_>) -> Argument {
        if node.kind() != "argument" {
            return Argument {
                name: None,
                value: self.expression(node),
                spread: false,
            };
        }
        let name = node.child_by_field_name("name");
        let Some(value) = children(node)
            .into_iter()
            .find(|n| Some(*n) != name && n.kind() != "reference_modifier")
        else {
            return Argument {
                name: None,
                value: Expr {
                    kind: name.map_or(ExprKind::Null, |n| ExprKind::Const(self.of(n).to_owned())),
                    span: span(node),
                },
                spread: false,
            };
        };
        let spread = value.kind() == "variadic_unpacking";
        let inner = if spread {
            children(value).into_iter().next().unwrap_or(value)
        } else {
            value
        };
        Argument {
            name: name.map(|n| self.of(n).to_owned()),
            value: self.expression(inner),
            spread,
        }
    }

    /// The fixed name in a field; none when the name is worked out while the code runs.
    fn fixed_name(&self, node: Node<'_>) -> Option<String> {
        let name = node.child_by_field_name("name")?;
        (name.kind() == "name").then(|| self.of(name).to_owned())
    }

    /// The class a node names; none when it is a value.
    fn fixed_class(&self, node: Node<'_>) -> Option<String> {
        matches!(
            node.kind(),
            "name" | "qualified_name" | "relative_name" | "relative_scope"
        )
        .then(|| self.class_name(self.of(node)))
    }

    /// A call whose name is worked out while the code runs.
    fn dynamic(&mut self, node: Node<'_>, arguments: Vec<Argument>) -> ExprKind {
        let callee = ["object", "scope", "function"]
            .iter()
            .find_map(|f| node.child_by_field_name(f))
            .map_or(
                Expr {
                    kind: ExprKind::Null,
                    span: span(node),
                },
                |n| self.expression(n),
            );
        ExprKind::CallValue(Box::new(callee), arguments)
    }

    /// A call.
    fn call(&mut self, node: Node<'_>) -> ExprKind {
        let arguments = self.arguments(
            node.child_by_field_name("arguments")
                .or_else(|| child_of(node, &["arguments"])),
        );
        match node.kind() {
            "function_call_expression" => match node.child_by_field_name("function") {
                Some(name) if matches!(name.kind(), "name" | "qualified_name" | "relative_name") => {
                    ExprKind::Call(self.of(name).trim_start_matches('\\').to_owned(), arguments)
                }
                _ => self.dynamic(node, arguments),
            },
            "scoped_call_expression" => {
                let class = node
                    .child_by_field_name("scope")
                    .and_then(|n| self.fixed_class(n));
                match (class, self.fixed_name(node)) {
                    (Some(class), Some(name)) => ExprKind::StaticCall(class, name, arguments),
                    _ => self.dynamic(node, arguments),
                }
            }
            "object_creation_expression" => {
                let class = children(node).into_iter().find_map(|n| self.fixed_class(n));
                if let Some(class) = class {
                    ExprKind::New(class, arguments)
                } else {
                    let mut inside: Vec<Expr> = arguments.into_iter().map(|a| a.value).collect();
                    inside.extend(self.nameless_class(node));
                    ExprKind::Unknown("object_creation_expression".to_owned(), inside)
                }
            }
            _ => match self.fixed_name(node) {
                Some(name) => {
                    let object = self.field(node, "object");
                    ExprKind::MethodCall(Box::new(object), name, arguments)
                }
                None => self.dynamic(node, arguments),
            },
        }
    }

    /// The methods of a class without a name, each as a function without one.
    fn nameless_class(&mut self, node: Node<'_>) -> Vec<Expr> {
        let Some(class) = child_of(node, &["anonymous_class"]) else {
            return Vec::new();
        };
        let body = class
            .child_by_field_name("body")
            .or_else(|| child_of(class, &["declaration_list"]));
        body.map_or_default(children)
            .into_iter()
            .filter(|n| n.kind() == "method_declaration")
            .map(|n| {
                let method = self.function(n);
                Expr {
                    kind: ExprKind::Closure(Closure {
                        parameters: method.parameters,
                        body: method.body.unwrap_or_default(),
                    }),
                    span: method.span,
                }
            })
            .collect()
    }

    /// A read of a constant, a property or an element.
    fn access(&mut self, node: Node<'_>) -> ExprKind {
        match node.kind() {
            "class_constant_access_expression" => {
                let inside = children(node);
                let class = inside.first().and_then(|n| self.fixed_class(*n));
                match (class, inside.get(1)) {
                    (Some(class), Some(name)) => ExprKind::ClassConst(class, self.of(*name).to_owned()),
                    (Some(class), None) => ExprKind::ClassConst(class, "class".to_owned()),
                    _ => ExprKind::Unknown("class_constant_access_expression".to_owned(), Vec::new()),
                }
            }
            "scoped_property_access_expression" => {
                let class = node
                    .child_by_field_name("scope")
                    .and_then(|n| self.fixed_class(n));
                match class {
                    Some(class) => ExprKind::StaticProperty(class, self.variable_of(node, "name")),
                    None => ExprKind::Unknown("scoped_property_access_expression".to_owned(), Vec::new()),
                }
            }
            "subscript_expression" => {
                let inside = children(node);
                let base = inside.first().map_or(
                    Expr {
                        kind: ExprKind::Null,
                        span: span(node),
                    },
                    |n| self.expression(*n),
                );
                let index = inside.get(1).map(|n| Box::new(self.expression(*n)));
                ExprKind::Index(Box::new(base), index)
            }
            _ => {
                let object = self.field(node, "object");
                match self.fixed_name(node) {
                    Some(name) => ExprKind::Property(Box::new(object), name),
                    None => ExprKind::Unknown("dynamic_property".to_owned(), vec![object]),
                }
            }
        }
    }
}

/// Adds fixed text to a template, joined with the text before it.
fn push_text(parts: &mut Vec<Part>, text: &str) {
    if let Some(Part::Text(last)) = parts.last_mut() {
        last.push_str(text);
    } else {
        parts.push(Part::Text(text.to_owned()));
    }
}
