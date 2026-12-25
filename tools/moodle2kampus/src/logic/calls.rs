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

//! The calls of a function: those of the platform with an equal in Kampus, those of the plugin itself and those of the
//! language that are the same in Rust.

use super::body::{Body, Done, Fields, Held, stop};
use super::expr::short;
use super::out::{ASKS, CHANGES, Out, PUBLISHES};
use super::taken::Parameter;
use super::value::{Absent, Code, Fixed, How, Seen, Ty};
use crate::model::{SettingKind, name};
use crate::php::{Argument, Block, ClassDecl, Expr, ExprKind, expressions, expressions_of};
use crate::translate::events::field as payload_field;
use crate::write::text::constant;

/// What only tells something to whoever looks at the console.
const TOLD: &[&str] = &["mtrace", "debugging", "error_log"];

/// What a function that is written whole leaves out, in words.
pub(super) fn unsaid(block: &Block) -> Option<String> {
    let mut tells = false;
    expressions(block, &mut |e| {
        tells |= matches!(&e.kind, ExprKind::Call(name, _) if TOLD.contains(&name.as_str()));
    });
    tells.then(|| "what it told whoever looked at the console".to_owned())
}

/// What does nothing in Kampus: the session is open already, and what a program writes goes to its log.
const NOTHING: &[&str] = &[
    "mtrace",
    "debugging",
    "error_log",
    "raise_memory_limit",
    "set_time_limit",
    "ignore_user_abort",
    "defined",
];

/// Why a call is not read.
const ARGUMENTS: &str = "it gives the arguments of a call in a way the converter does not read";

/// Why a text that is ready for a page is only given to whoever shows it.
pub(super) const FOR_A_PAGE: &str = "it does something else than show a text that is ready for a page";

/// Why the values of an expression are not worked out one after the other.
pub(super) const MEANWHILE: &str = "it does something in the middle of an expression";

/// A text to look for in another one: its letter, when it has only one.
fn pattern(text: &Code) -> String {
    match &text.fixed {
        Some(Fixed::Text(fixed)) => {
            let mut letters = fixed.chars();
            match (letters.next(), letters.next()) {
                (Some(letter), None) => format!("{letter:?}"),
                _ => text.lend(),
            }
        }
        _ => text.lend(),
    }
}

/// The answer of a question, as a condition in one piece.
fn question(text: &str) -> Code {
    Code {
        whole: true,
        ..Code::condition(text, format!("!{text}"))
    }
}

/// Whether some expressions only give values, so nothing is lost when they are not worked out.
fn only_values(arguments: &[Argument]) -> bool {
    let mut only = true;
    for argument in arguments {
        expressions_of(&argument.value, &mut |e| {
            only &= !matches!(
                e.kind,
                ExprKind::Assign(..)
                    | ExprKind::Step(..)
                    | ExprKind::MethodCall(..)
                    | ExprKind::StaticCall(..)
                    | ExprKind::Unknown(..)
            );
        });
    }
    only
}

/// Whether an expression is the database of the platform.
fn is_database(e: &Expr) -> bool {
    matches!(&e.kind, ExprKind::Var(name) if name == "DB")
}

impl Body<'_, '_> {
    /// Does what an expression does, when nobody uses what it answers; false when it is only a value.
    pub(super) fn done(&mut self, e: &Expr) -> Done<bool> {
        match &e.kind {
            ExprKind::Call(function, arguments) => match function.as_str() {
                "require_login" if arguments.is_empty() => Ok(true),
                "require_capability" => {
                    let asked = self.permission(e, arguments, "require")?;
                    self.push(e, Out::Do(asked))?;
                    Ok(true)
                }
                "message_send" => {
                    let Some(message) = arguments.first() else {
                        return stop(e, "it sends a notification without saying which");
                    };
                    let Held::Message(fields) = self.hold(&message.value, None)? else {
                        return stop(e, "the notification is put together somewhere else");
                    };
                    let told = self.tell(e, &fields)?;
                    self.push(e, Out::Do(told))?;
                    Ok(true)
                }
                name => Ok(NOTHING.contains(&name) && only_values(arguments)),
            },
            ExprKind::StaticCall(_, method, arguments) if method == "validate_context" => {
                self.enter(e, arguments)?;
                Ok(true)
            }
            ExprKind::StaticCall(class, _, arguments) => {
                Ok(short(class) == "core_php_time_limit" && only_values(arguments))
            }
            ExprKind::MethodCall(object, method, arguments) => self.done_by(e, object, method, arguments),
            _ => Ok(false),
        }
    }

    /// Asks whether whoever asks is let into the course of a scope; everybody is into the campus.
    fn enter(&mut self, e: &Expr, arguments: &[Argument]) -> Done<()> {
        let [context] = arguments else {
            return stop(e, ARGUMENTS);
        };
        let scope = self.value(&context.value)?;
        if scope.ty != Ty::Scope {
            return stop(e, "it asks whether somebody enters something that is not a scope");
        }
        if !self.actor {
            return stop(
                e,
                "it asks whether whoever asks enters somewhere, and nobody asks here",
            );
        }
        if !self.program.model.needs_courses() {
            return if scope.text.contains("self.platform()") {
                Ok(())
            } else {
                stop(e, "it uses courses, and nothing the plugin declares is of one")
            };
        }
        self.errors
            .insert("`permission_denied` for who is not let into the course".to_owned());
        self.push(
            e,
            Out::Do(format!("{ASKS}self.enter(actor, {}).await?", scope.text)),
        )
    }

    /// Does what a method does.
    fn done_by(&mut self, e: &Expr, object: &Expr, method: &str, arguments: &[Argument]) -> Done<bool> {
        if is_database(object) || self.program.own_method(self.class, object, method).is_some() {
            return Ok(false);
        }
        match (self.hold(object, None)?, method) {
            (Held::Event(event, fields), "trigger") => {
                let published = self.publish(e, event, &fields)?;
                self.push(e, Out::Do(published))?;
                Ok(true)
            }
            (Held::Event(..), "add_record_snapshot") => Ok(true),
            (Held::Value(code), "close") if matches!(code.ty, Ty::List(_)) => Ok(true),
            (Held::Cache(cache), "delete") => {
                let Some(key) = arguments.first() else {
                    return stop(e, "it forgets something without saying what");
                };
                let code = self.value(&key.value)?;
                let key = self.fitted(&key.value, &code, &Ty::Text)?;
                let forgets = format!("{ASKS}self.forget({cache}, {}).await?", key.lend());
                self.push(e, Out::Do(forgets))?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// A fixed text among some arguments.
    fn fixed_text(&self, arguments: &[Argument], at: usize) -> Option<String> {
        match self.program.fixed(self.class, &arguments.get(at)?.value) {
            Some(Fixed::Text(text)) => Some(text),
            _ => None,
        }
    }

    /// A question about a permission, as a call of the service.
    fn permission(&mut self, e: &Expr, arguments: &[Argument], asks: &str) -> Done<String> {
        let Some(context) = arguments.get(1) else {
            return stop(e, "it asks for a permission without saying where");
        };
        if arguments.len() > 3 {
            return stop(e, "it asks for a permission in a way of its own");
        }
        let Some(capability) = self.fixed_text(arguments, 0) else {
            return stop(e, "the permission it asks for is worked out while the code runs");
        };
        let Some(permission) = self.program.model.permission_from(&capability) else {
            return stop(
                e,
                format!("it asks for `{capability}`, a permission of the platform"),
            );
        };
        let known = format!("crate::permissions::{}", constant(&permission.name));
        let who = match arguments.get(2) {
            None if self.actor => "actor".to_owned(),
            None => {
                return stop(
                    e,
                    "it asks whether whoever asks may do something, and nobody asks here",
                );
            }
            Some(who) => {
                let held = self.hold(&who.value, None)?;
                let who = Self::identified(&who.value, &held)?;
                format!("&Actor::Principal(PrincipalId::from_uuid({}))", who.text)
            }
        };
        let scope = self.value(&context.value)?;
        if scope.ty != Ty::Scope {
            return stop(e, "it asks for a permission in something that is not a scope");
        }
        if asks == "require" {
            self.errors.insert(format!(
                "`permission_denied` without the permission `{}`",
                permission.name
            ));
        }
        Ok(format!(
            "{ASKS}self.{asks}({who}, {known}, {}).await?",
            scope.text
        ))
    }

    /// The identifier of what is given: itself, or that of the row or the record.
    fn identified(e: &Expr, held: &Held) -> Done<Code> {
        let code = match held {
            Held::Fields(fields) => match fields.get("id") {
                Some(Held::Value(code)) => code.clone(),
                _ => return stop(e, "what it gives has no identifier"),
            },
            Held::Value(code) => match &code.ty {
                Ty::Row(_) => Code::held(format!("{}.id", code.piece()), Ty::Uuid),
                Ty::Course => Code::free(format!("{}.id.as_uuid()", code.piece()), Ty::Uuid),
                _ => code.clone(),
            },
            Held::Thing(code) => code.clone(),
            _ => return stop(e, "what it gives has no identifier"),
        };
        if code.ty == Ty::Uuid {
            Ok(code)
        } else {
            stop(
                e,
                format!(
                    "an identifier is needed there and the code gives {}",
                    code.ty.words()
                ),
            )
        }
    }

    /// Publishes an event.
    fn publish(&mut self, e: &Expr, event: usize, fields: &Fields) -> Done<String> {
        if !fields.sure() {
            return stop(e, "what an event carries depends on a condition");
        }
        let Some(declared) = self.program.model.events.get(event) else {
            return stop(e, "it publishes an event the plugin does not declare");
        };
        let mut carried: Vec<(String, Code)> = Vec::new();
        let (mut object, mut scope) = ("None".to_owned(), None);
        for (key, held) in &fields.list {
            match key.as_str() {
                "objectid" => {
                    let code = self.settle(e, held, None)?;
                    object = self.fitted(e, &code, &Ty::Opt(Box::new(Ty::Uuid)))?.text;
                }
                "context" => {
                    let code = self.settle(e, held, None)?;
                    if code.ty != Ty::Scope {
                        return stop(e, "an event happens in something that is not a scope");
                    }
                    scope = Some(code.text);
                }
                "relateduserid" => carried.push(("account".to_owned(), self.settle(e, held, None)?)),
                "other" => {
                    let Held::Fields(other) = held else {
                        return stop(e, "what an event carries is put together somewhere else");
                    };
                    for (key, held) in &other.list {
                        carried.push((payload_field(key), self.settle(e, held, None)?));
                    }
                }
                "contextid" if fields.get("context").is_none() => {
                    return stop(e, "an event says where it happens by a number");
                }
                "contextid" | "courseid" | "anonymous" => {}
                other => return stop(e, format!("an event is given `{other}`")),
            }
        }
        if let Some((name, _)) = carried.iter().find(|(name, _)| !declared.fields.contains(name)) {
            return stop(e, format!("an event carries `{name}`, which it does not declare"));
        }
        let payload: Vec<String> = declared
            .fields
            .iter()
            .map(|field| {
                let value = carried
                    .iter()
                    .find(|(name, code)| name == field && code.ty != Ty::Null)
                    .map_or_else(|| "null".to_owned(), |(_, code)| code.lend());
                format!("{field:?}: {value}")
            })
            .collect();
        let mut given = String::new();
        if let Some(scope) = scope {
            given.push_str(&format!("scope: Some({scope}.as_uuid()), "));
        }
        if self.actor {
            given.push_str(&format!("actor: Some({}), ", self.person(e)?.text));
        }
        self.writes = true;
        let new = format!(
            "Publish::new(crate::events::{}, {object}, json!({{ {} }}))",
            constant(&declared.name),
            payload.join(", ")
        );
        let event = if given.is_empty() {
            new
        } else {
            format!("Publish {{ {given}..{new} }}")
        };
        Ok(format!("self.publish_in({PUBLISHES}{event}).await?"))
    }

    /// Sends a notification.
    fn tell(&mut self, e: &Expr, fields: &Fields) -> Done<String> {
        if !fields.sure() {
            return stop(e, "what a notification says depends on a condition");
        }
        let kind = match fields.get("name") {
            Some(Held::Value(Code {
                fixed: Some(Fixed::Text(text)),
                ..
            })) => text.clone(),
            _ => return stop(e, "the kind of a notification is worked out while the code runs"),
        };
        let Some(notification) = self.program.model.notifications.iter().find(|n| n.source == kind) else {
            return stop(
                e,
                format!("it sends `{kind}`, a kind of notification the plugin does not declare"),
            );
        };
        let says = [
            "subject",
            "fullmessage",
            "fullmessagehtml",
            "smallmessage",
            "attachment",
        ];
        if fields.list.iter().any(|(key, _)| says.contains(&key.as_str())) {
            return stop(
                e,
                "it writes the text of a notification, which is a template now: say which values it gives it",
            );
        }
        let Some(to) = fields.get("userto") else {
            return stop(e, "a notification does not say whom it is for");
        };
        let to = Self::identified(e, to)?;
        self.writes = true;
        Ok(format!(
            "{ASKS}{CHANGES}self.tell(crate::settings::notifications::{}, {}, json!({{}}), \
             &Uuid::now_v7().to_string()).await?",
            constant(&notification.name),
            to.text
        ))
    }

    /// What a method of a class makes that is not a value yet: an event, a cache or the parameters of an operation.
    pub(super) fn made_by_class(
        &mut self,
        e: &Expr,
        class: &str,
        method: &str,
        arguments: &[Argument],
    ) -> Done<Option<Held>> {
        if method == "validate_parameters"
            && let Some(given) = arguments.get(1)
        {
            return self.hold(&given.value, None).map(Some);
        }
        if short(class) == "cache" && method == "make" {
            let (Some(of), Some(area)) = (self.fixed_text(arguments, 0), self.fixed_text(arguments, 1))
            else {
                return stop(e, "the cache is worked out while the code runs");
            };
            if arguments.len() > 2 || !self.program.is_own(&of) {
                return stop(
                    e,
                    format!("it uses the cache `{area}` of `{of}`, or a part of it"),
                );
            }
            let cache = self.program.model.caches.iter().find(|c| c.source == area);
            return match cache {
                Some(cache) => Ok(Some(Held::Cache(format!(
                    "crate::settings::caches::{}",
                    constant(&cache.name)
                )))),
                None => stop(
                    e,
                    format!("it uses the cache `{area}`, which is not one of the plugin"),
                ),
            };
        }
        if method == "create"
            && let Some(event) = self.program.event(class)
        {
            let Some(given) = arguments.first() else {
                return Ok(Some(Held::Event(event, Fields::default())));
            };
            return match self.hold(&given.value, None)? {
                Held::Fields(mut fields) => {
                    if let Some(who) = fields.get("userid") {
                        let is_actor = matches!(who, Held::Value(code) if code.text.starts_with("person("));
                        if !is_actor {
                            return stop(e, "an event says that somebody else did it");
                        }
                        fields.list.retain(|(name, _)| name != "userid");
                    }
                    Ok(Some(Held::Event(event, fields)))
                }
                Held::Value(code) if super::filter::is_empty(&code) => {
                    Ok(Some(Held::Event(event, Fields::default())))
                }
                _ => stop(e, "what an event carries is put together somewhere else"),
            };
        }
        Ok(None)
    }

    /// A call of a method of a class.
    pub(super) fn static_call(
        &mut self,
        e: &Expr,
        class: &str,
        method: &str,
        arguments: &[Argument],
    ) -> Done<Code> {
        if class.eq_ignore_ascii_case("static") && self.program.depends(self.class, method) {
            return stop(e, depends(method));
        }
        if let Some(own) = self.program.own_static(self.class, class, method) {
            return self.own(e, own, arguments);
        }
        match (class.trim_start_matches("core\\"), method) {
            ("context_course" | "context\\course", "instance") => self.course_scope(e, arguments),
            ("context_system" | "context\\system", "instance") => {
                Ok(Code::free(format!("{ASKS}self.platform().await?"), Ty::Scope))
            }
            ("core_text", "strtolower" | "strtoupper") => {
                self.language(e, &format!("mb_{method}"), arguments)
            }
            _ => stop(e, format!("it uses `{}::{method}` of the platform", short(class))),
        }
    }

    /// The course the first argument names.
    fn course_named(&mut self, e: &Expr, arguments: &[Argument]) -> Done<Code> {
        let Some(course) = arguments.first() else {
            return stop(e, "it looks for a course without saying which");
        };
        let must = arguments
            .iter()
            .skip(1)
            .all(|a| matches!(&a.value.kind, ExprKind::Const(name) if name == "MUST_EXIST"));
        if !must {
            return stop(e, "it looks for a course that may not be there");
        }
        if !self.program.model.needs_courses() {
            return stop(e, "it uses courses, and nothing the plugin declares is of one");
        }
        let held = self.hold(&course.value, None)?;
        let course = Self::identified(&course.value, &held)?;
        self.errors.insert("`not_found` for an unknown course".to_owned());
        Ok(course)
    }

    /// The scope of a course.
    fn course_scope(&mut self, e: &Expr, arguments: &[Argument]) -> Done<Code> {
        let course = self.course_named(e, arguments)?;
        let mut scope = Code::free(
            format!("{ASKS}self.course_scope({}).await?", course.text),
            Ty::Scope,
        );
        scope.course = Some(Box::new(course));
        Ok(scope)
    }

    /// A call of a method of something.
    pub(super) fn method_call(
        &mut self,
        e: &Expr,
        object: &Expr,
        method: &str,
        arguments: &[Argument],
    ) -> Done<Code> {
        if is_database(object) {
            return self.database(e, method, arguments);
        }
        if matches!(&object.kind, ExprKind::Var(name) if name == "this")
            && self.program.depends(self.class, method)
        {
            return stop(e, depends(method));
        }
        if let Some(own) = self.program.own_method(self.class, object, method) {
            return self.own(e, own, arguments);
        }
        if let ExprKind::Var(php) = &object.kind {
            return stop(e, format!("it uses `{method}` of `{}`", name::snake(php)));
        }
        stop(e, format!("it uses `{method}` of an object of the platform"))
    }

    /// What a function of the plugin is given for one of its parameters.
    fn argument(
        &mut self,
        e: &Expr,
        called: &str,
        parameter: &Parameter,
        argument: Option<&Expr>,
        of: Option<&ClassDecl>,
    ) -> Done<Code> {
        let (at, value) = match (argument, &parameter.default) {
            (Some(argument), _) => {
                let held = self.hold(argument, Some(&parameter.ty))?;
                let value = if parameter.thing {
                    Self::identified(argument, &held)?
                } else {
                    self.settle(argument, &held, Some(&parameter.ty))?
                };
                let is_yes_or_no = parameter.ty == Ty::Bool && parameter.seen.exact;
                let value = if is_yes_or_no && value.ty == Ty::Int {
                    self.truth_value(argument)?
                } else {
                    value
                };
                (argument, value)
            }
            (None, Some(default)) => match (self.program.fixed(of, default), &default.kind) {
                (Some(fixed), _) => (e, Code::fixed(fixed)),
                (None, ExprKind::Array(items)) if items.is_empty() => {
                    let empty = if parameter.ty == Ty::Json {
                        "&Value::Array(Vec::new())"
                    } else {
                        "&[]"
                    };
                    (e, Code::lent(empty, parameter.ty.clone()))
                }
                _ => return stop(e, "the default of a parameter is worked out"),
            },
            (None, None) => return stop(e, "a call gives fewer values than the function takes"),
        };
        let value = self.fitted(at, &value, &parameter.ty)?;
        if matches!(parameter.ty, Ty::Opt(_)) && !parameter.seen.absent.takes(value.seen().absent) {
            return stop(
                at,
                format!("`{called}` tells nothing, no and zero apart, and it is given another one"),
            );
        }
        if value.seen().shown {
            return stop(at, FOR_A_PAGE);
        }
        Ok(value)
    }

    /// A call of a function of the plugin.
    fn own(&mut self, e: &Expr, own: usize, arguments: &[Argument]) -> Done<Code> {
        let signature = match self.program.signature(own) {
            Ok(signature) => signature,
            Err(why) => return stop(e, why),
        };
        if !signature.whole && self.writes {
            return stop(
                e,
                format!(
                    "it calls `{}`, which is not whole yet, after it changed something",
                    signature.name
                ),
            );
        }
        if signature.answers == Ty::Json {
            return stop(e, format!("what `{}` answers is not known", signature.name));
        }
        if signature.actor && !self.actor {
            return stop(
                e,
                format!("`{}` asks who is asking, and nobody asks here", signature.name),
            );
        }
        if arguments.iter().any(|a| a.spread || a.name.is_some()) {
            return stop(e, ARGUMENTS);
        }
        let before = self.so_far();
        let of = self.program.owns[own].class;
        let mut given = Vec::new();
        if signature.actor {
            given.push("actor".to_owned());
        }
        for parameter in &signature.parameters {
            let argument = arguments.get(parameter.position).map(|a| &a.value);
            let value = self.argument(e, &signature.name, parameter, argument, of)?;
            given.push(value.lend());
        }
        if self.so_far() != before {
            return stop(e, MEANWHILE);
        }
        self.errors.extend(signature.errors.iter().cloned());
        if !signature.whole {
            self.errors
                .insert(format!("`unavailable` until `{}` is whole", signature.name));
        }
        self.writes |= signature.writes;
        let mut text = String::new();
        if signature.writes {
            text.push(CHANGES);
        }
        if signature.receiver && signature.awaits {
            text.push(ASKS);
        }
        text.push_str(if signature.receiver { "self." } else { "Self::" });
        text.push_str(&format!("{}({})", signature.name, given.join(", ")));
        if signature.awaits {
            text.push_str(".await");
        }
        if signature.fails {
            text.push('?');
        }
        Ok(if signature.answers == Ty::Bool {
            question(&text)
        } else {
            Code::free(text, signature.answers.clone()).with(signature.seen)
        })
    }

    /// A call of a function by its name.
    pub(super) fn call(&mut self, e: &Expr, function: &str, arguments: &[Argument]) -> Done<Code> {
        if let Some(own) = self.program.own_function(function) {
            return self.own(e, own, arguments);
        }
        if arguments.iter().any(|a| a.spread || a.name.is_some()) {
            return stop(e, ARGUMENTS);
        }
        match function {
            "isset" | "empty" | "is_null" => self.truth_value(e),
            "time" if arguments.is_empty() => Ok(Code::free("self.now()", Ty::Instant).exact()),
            "has_capability" => Ok(question(&self.permission(e, arguments, "may")?)),
            "get_config" => self.setting(e, arguments),
            "get_string" => self.text(e, arguments),
            "get_course" => {
                let course = self.course_named(e, arguments)?;
                Ok(Code::free(
                    format!(
                        "{ASKS}self.courses.course(CourseId::from_uuid({})).await?",
                        course.text
                    ),
                    Ty::Course,
                ))
            }
            "is_enrolled" => self.takes_part(e, arguments),
            "intval" if arguments.len() == 1 => self.value(&Expr {
                kind: ExprKind::Cast("int".to_owned(), Box::new(arguments[0].value.clone())),
                span: e.span,
            }),
            "format_string" | "s" if arguments.len() == 1 => {
                let value = self.value(&arguments[0].value)?;
                if value.ty == Ty::Text {
                    let seen = Seen {
                        shown: true,
                        ..value.seen()
                    };
                    Ok(value.with(seen))
                } else {
                    stop(e, format!("it shows {} as a text", value.ty.words()))
                }
            }
            _ if self.program.equivalences.is_php_function(function) => self.language(e, function, arguments),
            _ => stop(e, format!("it uses `{function}` of the platform")),
        }
    }

    /// Whether somebody takes part in the course of a scope.
    fn takes_part(&mut self, e: &Expr, arguments: &[Argument]) -> Done<Code> {
        let is_now = arguments.len() == 4
            && self.fixed_text(arguments, 2).is_some_and(|may| may.is_empty())
            && self.program.fixed(self.class, &arguments[3].value) == Some(Fixed::Bool(true));
        let (Some(context), true) = (arguments.first(), is_now) else {
            return stop(
                e,
                "it counts those whose enrolment is suspended, or asks also what they may do",
            );
        };
        let scope = self.value(&context.value)?;
        let Some(course) = scope.course else {
            return stop(e, "the course of a scope is not known here");
        };
        let who = match arguments.get(1) {
            None => self.person(e)?,
            Some(who) if who.value.kind == ExprKind::Null => self.person(e)?,
            Some(who) => {
                let held = self.hold(&who.value, None)?;
                Self::identified(&who.value, &held)?
            }
        };
        Ok(question(&format!(
            "{ASKS}self.takes_part({}, {}).await?",
            course.text, who.text
        )))
    }

    /// The value of a setting of the plugin.
    fn setting(&mut self, e: &Expr, arguments: &[Argument]) -> Done<Code> {
        let (Some(of), Some(key)) = (self.fixed_text(arguments, 0), self.fixed_text(arguments, 1)) else {
            return stop(e, "it reads every setting at once, or one that is worked out");
        };
        if !self.program.is_own(&of) {
            return stop(e, format!("it reads the setting `{key}` of `{of}`"));
        }
        let Some(setting) = self.program.model.setting_from(&key) else {
            return stop(
                e,
                format!("it reads `{key}`, which is not a setting that is declared"),
            );
        };
        let (reads, ty) = match &setting.kind {
            SettingKind::Boolean { .. } => ("setting_on", Ty::Bool),
            SettingKind::Integer { .. } => ("setting_number", Ty::Int),
            SettingKind::Choice { .. } | SettingKind::Text { .. } => ("setting_text", Ty::Text),
            _ => return stop(e, "it reads a setting that is not a text or a number"),
        };
        let scope = self
            .known
            .variables
            .values()
            .find_map(|v| match &v.held {
                Held::Value(code) if code.ty == Ty::Scope => Some(code.text.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "self.platform().await?".to_owned());
        let text = format!(
            "{ASKS}self.{reads}(crate::settings::campus::{}, {scope}).await?",
            constant(&setting.name)
        );
        let code = if ty == Ty::Bool {
            question(&text)
        } else {
            Code::free(text, ty)
        };
        Ok(code.with(Seen {
            absent: Absent::Several,
            ..Seen::default()
        }))
    }

    /// The key of a text of the plugin.
    fn text(&mut self, e: &Expr, arguments: &[Argument]) -> Done<Code> {
        let Some(key) = self.fixed_text(arguments, 0) else {
            return stop(e, "the text it asks for is worked out while the code runs");
        };
        let of = self.fixed_text(arguments, 1).unwrap_or_default();
        if !self.program.is_own(&of) {
            return stop(e, format!("it uses the text `{key}` of the platform"));
        }
        if arguments.len() > 2 {
            return stop(
                e,
                format!("it puts values inside the text `{key}`, which the client writes now"),
            );
        }
        match self.program.text_key(&key) {
            Some(key) => Ok(Code::lent(format!("{key:?}"), Ty::Key)),
            None => stop(
                e,
                format!("it uses the text `{key}`, which the plugin does not have"),
            ),
        }
    }

    /// A function of the language.
    fn language(&mut self, e: &Expr, function: &str, arguments: &[Argument]) -> Done<Code> {
        let mut values = Vec::with_capacity(arguments.len());
        let before = self.so_far();
        for argument in arguments {
            values.push(self.value(&argument.value)?);
        }
        if self.so_far() != before && values.len() > 1 {
            return stop(e, MEANWHILE);
        }
        if values.iter().any(|v| v.seen().shown) {
            return stop(e, FOR_A_PAGE);
        }
        let types: Vec<Ty> = values.iter().map(|v| v.ty.clone()).collect();
        let text = |code: String| Ok(Code::free(code, Ty::Text).exact());
        let not_empty = |value: &Code| matches!(&value.fixed, Some(Fixed::Text(text)) if !text.is_empty());
        match (function, types.as_slice()) {
            ("trim", [Ty::Text]) => {
                let trimmed = format!("trimmed({})", values[0].lend());
                if values[0].how == How::Free {
                    text(trimmed + ".to_owned()")
                } else {
                    Ok(Code::lent(trimmed, Ty::Text).exact())
                }
            }
            ("strtolower", [Ty::Text]) => text(format!("{}.to_ascii_lowercase()", values[0].piece())),
            ("strtoupper", [Ty::Text]) => text(format!("{}.to_ascii_uppercase()", values[0].piece())),
            ("mb_strtolower", [Ty::Text]) => text(format!("{}.to_lowercase()", values[0].piece())),
            ("mb_strtoupper", [Ty::Text]) => text(format!("{}.to_uppercase()", values[0].piece())),
            ("count" | "sizeof", [Ty::List(_)]) => {
                Ok(Code::free(format!("count({})", values[0].lend()), Ty::Int).exact())
            }
            ("implode" | "join", [Ty::Text, Ty::List(of)]) if **of == Ty::Text => {
                text(format!("{}.join({})", values[1].piece(), values[0].lend()))
            }
            ("explode", [Ty::Text, Ty::Text]) if not_empty(&values[0]) => Ok(Code::free(
                format!(
                    "{}.split({}).map(ToOwned::to_owned).collect::<Vec<String>>()",
                    values[1].piece(),
                    pattern(&values[0])
                ),
                Ty::List(Box::new(Ty::Text)),
            )),
            ("str_replace", [Ty::Text, Ty::Text, Ty::Text]) if not_empty(&values[0]) => text(format!(
                "{}.replace({}, {})",
                values[2].piece(),
                pattern(&values[0]),
                values[1].lend()
            )),
            ("max" | "min", [Ty::Int, Ty::Int] | [Ty::Instant, Ty::Instant] | [Ty::Decimal, Ty::Decimal]) => {
                let first = usize::from(values[0].fixed.is_some());
                Ok(Code::free(
                    format!("{}.{function}({})", values[first].piece(), values[1 - first].text),
                    values[first].ty.clone(),
                ))
            }
            ("in_array", [needle, Ty::List(of)]) if *needle == **of && of.is_copy() => Ok(question(
                &format!("{}.contains(&{})", values[1].piece(), values[0].piece()),
            )),
            ("array_values", [Ty::List(_)]) => {
                let list = values.remove(0);
                let seen = Seen {
                    keyed: false,
                    ..list.seen()
                };
                Ok(list.with(seen))
            }
            ("array_keys", [Ty::List(of)]) if matches!(**of, Ty::Row(_)) && values[0].seen().keyed => {
                Ok(Code::free(
                    format!(
                        "{}.iter().map(|row| row.id).collect::<Vec<Uuid>>()",
                        values[0].piece()
                    ),
                    Ty::List(Box::new(Ty::Uuid)),
                ))
            }
            ("reset" | "current", [Ty::List(of)]) if !of.is_open() => {
                let ty = Ty::Opt(of.clone());
                let first = if values[0].how == How::Free {
                    Code::free(format!("{}.into_iter().next()", values[0].piece()), ty)
                } else if of.is_copy() {
                    Code::free(format!("{}.first().copied()", values[0].piece()), ty)
                } else {
                    Code::lent(format!("{}.first()", values[0].piece()), ty)
                };
                Ok(first.missing(Absent::False))
            }
            _ => stop(e, format!("it uses `{function}` of the language")),
        }
    }
}

/// Why a call of a method that other classes have too is not certain.
fn depends(method: &str) -> String {
    format!("which `{method}` runs depends on the class of the object")
}
