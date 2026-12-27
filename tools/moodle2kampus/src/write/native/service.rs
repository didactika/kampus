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

//! The service of the plugin: what it asks Kampus for, its functions, and what it keeps of each person.

use super::Crate;
use crate::logic::outside;
use crate::model::{Caller, LogicState, Model, Piece};
use crate::write::text::{comment, constant, doc, quoted};

/// The parts of Kampus the service holds, as its fields: the name, the type, what it is for and how it is imported.
pub(super) const PARTS: [(&str, &str, &str, &str); 6] = [
    (
        "db",
        "Database",
        "The database of the installation",
        "use kampus_db::Database;\n",
    ),
    (
        "access",
        "Access",
        "Access, for what each person may do",
        "use kampus_access::Access;\n",
    ),
    (
        "clock",
        "Arc<dyn Clock>",
        "Where the present comes from",
        "use kampus_common::Clock;\n",
    ),
    (
        "courses",
        "Courses",
        "Courses, for their scopes and who takes part",
        "use kampus_courses::Courses;\n",
    ),
    (
        "notify",
        "Notify",
        "Notifications",
        "use kampus_notify::Notify;\n",
    ),
    (
        "cache",
        "Arc<dyn Cache>",
        "What may be forgotten at any time",
        "use kampus_cache::Cache;\n",
    ),
];

/// The parts a plugin needs.
pub(super) fn parts(model: &Model) -> Vec<&'static (&'static str, &'static str, &'static str, &'static str)> {
    PARTS
        .iter()
        .filter(|(name, ..)| match *name {
            "courses" => model.needs_courses(),
            "notify" => !model.notifications.is_empty(),
            "cache" => !model.caches.is_empty(),
            _ => true,
        })
        .collect()
}

/// Writes `src/service`, `src/support` and `src/privacy`.
pub(super) fn write(files: &mut Crate<'_>) {
    register(files);
    support(files);
    if !files.model.personal.is_empty() {
        privacy(files);
    }
}

/// Writes `src/service/mod.rs` and the file of each group of pieces.
fn register(files: &mut Crate<'_>) {
    let model = files.model;
    let service = &model.identity.service;
    let mut modules: Vec<&str> = model.pieces.iter().map(|p| p.module.as_str()).collect();
    modules.sort_unstable();
    modules.dedup();
    let declared: String = modules.iter().map(|m| format!("mod {m};\n")).collect();
    let arguments: String = parts(model).iter().map(|_| "context.service()?,").collect();
    files.rust(
        "src/service/mod.rs",
        "The service of the plugin, one file per area",
        &format!(
            "{declared}\nuse kampus_common::Result;\nuse kampus_module::ServiceContext;\n\nuse crate::{service};\n\n/// Adds the \
             service of the plugin to those of the process.\n///\n/// # Errors\n///\n/// `internal` (`module.service_missing`) \
             when a service it needs is not there.\npub fn register(context: ServiceContext) -> Result<ServiceContext> {{\n    \
             let service = {service}::new({arguments});\n    Ok(context.with(service))\n}}\n"
        ),
    );
    for module in modules {
        let pieces: Vec<&Piece> = model.pieces.iter().filter(|p| p.module == module).collect();
        file(files, module, &pieces);
    }
}

/// What each file of the service is.
fn about(module: &str) -> String {
    match module {
        "operations" => "What the operations of the API do".to_owned(),
        "jobs" => "What the jobs do".to_owned(),
        "listeners" => "What is done after each event".to_owned(),
        other => format!("What was in `{other}`"),
    }
}

/// Writes a file of the service.
fn file(files: &mut Crate<'_>, module: &str, pieces: &[&Piece]) {
    let model = files.model;
    let service = &model.identity.service;
    let mut body = String::new();
    for piece in pieces {
        body.push_str(&function(piece));
    }
    let rows = super::rows::read(model);
    let mut uses = String::new();
    for (module, names) in [
        ("kampus_access", vec!["Actor", "PrincipalId", "ScopeId"]),
        ("kampus_common", vec!["Error", "Result", "Timestamp"]),
        ("kampus_courses", vec!["Course", "CourseId"]),
        ("kampus_events", vec!["Publish"]),
        ("kampus_module", vec!["Event"]),
        ("rust_decimal", vec!["Decimal"]),
        ("serde_json", vec!["Value", "json!"]),
        ("uuid", vec!["Uuid"]),
        ("\ncrate::db::rows", rows.iter().map(String::as_str).collect()),
        ("crate::model", vec!["messages"]),
        ("crate::support", SUPPORT.iter().map(|(name, _)| *name).collect()),
    ] {
        let found: Vec<&str> = names
            .into_iter()
            .filter(|name| used(&body, name))
            .map(|name| name.trim_end_matches('!'))
            .collect();
        let line = module.strip_prefix('\n').unwrap_or(module);
        if line.len() < module.len() {
            uses.push('\n');
        }
        match found.as_slice() {
            [] => {}
            [only] => uses.push_str(&format!("use {line}::{only};\n")),
            _ => uses.push_str(&format!("use {line}::{{{}}};\n", found.join(", "))),
        }
    }
    let sql = if used(&body, "sql(") {
        format!("{{{service}, sql}}")
    } else {
        service.clone()
    };
    files.rust(
        &format!("src/service/{module}.rs"),
        &about(module),
        &format!(
            "{}\nuse crate::{sql};\n\nimpl {service} {{\n{}}}\n",
            uses.trim_start(),
            body.trim_end().to_owned() + "\n"
        ),
    );
}

/// The functions that support those of the service, with what each one is.
const SUPPORT: [(&str, &str); 9] = [
    (
        "between",
        "/// The seconds between two instants.\npub(crate) fn between(from: Timestamp, to: Timestamp) -> i64 {\n    \
         (to.as_offset_date_time() - from.as_offset_date_time()).whole_seconds()\n}\n\n",
    ),
    (
        "carried",
        "/// What an event says that something of it is, by its identifier.\npub(crate) fn carried(event: &Event, field: &str) -> \
         Result<Uuid> {\n    event\n        .payload\n        .get(field)\n        .and_then(Value::as_str)\n        \
         .and_then(|text| Uuid::parse_str(text).ok())\n        .ok_or_else(|| \
         Error::internal(\"COMPONENT.event_incomplete\").with_param(\"field\", field))\n}\n\n",
    ),
    (
        "count",
        "/// How many elements a list has.\npub(crate) fn count<T>(list: &[T]) -> i64 {\n    \
         i64::try_from(list.len()).unwrap_or(i64::MAX)\n}\n\n",
    ),
    (
        "filled",
        "/// Whether a text says something other than nothing or zero, which is when it counted as true in the plugin.\n\
         pub(crate) fn filled(text: &str) -> bool {\n    !text.is_empty() && text != \"0\"\n}\n\n",
    ),
    (
        "later",
        "/// An instant some seconds after another one, or before it when they are negative, among those \
         a date holds.\npub(crate) fn later(instant: Timestamp, seconds: i64) -> Timestamp {\n    let first = \
         time::OffsetDateTime::UNIX_EPOCH - time::Duration::days(719_162);\n    let moved = \
         instant.as_offset_date_time().saturating_add(time::Duration::seconds(seconds));\n    \
         Timestamp::from_offset_date_time(moved.max(first))\n}\n\n",
    ),
    (
        "only",
        "/// The only row found, when there is one: several are refused.\npub(crate) fn only<T>(mut found: Vec<T>) -> \
         Result<Option<T>> {\n    if found.len() > 1 {\n        return Err(Error::conflict(\"COMPONENT.several_rows\"));\n    }\n    \
         Ok(found.pop())\n}\n\n",
    ),
    (
        "person",
        "/// The account of whoever asks.\npub(crate) fn person(actor: &Actor) -> Result<Uuid> {\n    match actor {\n        \
         Actor::Principal(principal) | Actor::ViewAs(principal, _) => Ok(principal.as_uuid()),\n        Actor::Visitor(_) => \
         Err(Error::unauthenticated(\"COMPONENT.sign_in\")),\n    }\n}\n\n",
    ),
    (
        "trimmed",
        "/// A text without the blanks around it that the plugin took out.\npub(crate) fn trimmed(text: &str) -> &str {\n    \
         text.trim_matches([' ', '\\t', '\\n', '\\r', '\\0', '\\u{b}'])\n}\n\n",
    ),
    (
        "waiting",
        "/// The answer of a function nobody has written yet, with what it was in the plugin.\npub(crate) fn waiting<T>(source: \
         &str) -> std::future::Ready<Result<T>> {\n    \
         std::future::ready(Err(Error::unavailable(\"COMPONENT.not_written\").with_param(\"source\", source)))\n}\n\n",
    ),
];

/// Whether some code uses a name of its own and not one of something else. A function is looked for by its calls.
fn used(code: &str, name: &str) -> bool {
    let called =
        name.starts_with(|c: char| c.is_ascii_lowercase()) && name.chars().all(char::is_alphanumeric);
    let wanted = if name == "messages" {
        format!("{name}::")
    } else if called {
        format!("{name}(")
    } else {
        name.to_owned()
    };
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let code: String = code
        .lines()
        .filter(|line| !line.trim_start().starts_with("///"))
        .flat_map(|line| [line, "\n"])
        .collect();
    if name == "filled" && code.contains("(filled)") {
        return true;
    }
    outside(&code).lines().any(|line| {
        line.match_indices(&wanted).any(|(at, _)| {
            let before = &line[..at];
            let of_another = before.ends_with("::") || before.ends_with('.') && !before.ends_with("..");
            let follows = line[at + wanted.len()..].chars().next();
            let goes_on = wanted.ends_with(is_name) && follows.is_some_and(is_name);
            !(of_another || before.ends_with(is_name) || goes_on)
        })
    })
}

/// What is left of a function, for its documentation: to read it, when it is written.
fn left(piece: &Piece) -> String {
    let logic = &piece.logic;
    if logic.state == LogicState::Written {
        let mut draft = format!(
            "A draft of `{}` (line {} of `{}`): read one against the other before it is used.",
            piece.source, piece.line, piece.file
        );
        if !logic.left.is_empty() {
            draft.push_str(&format!(" It leaves out {}.", logic.left.join(", ")));
        }
        return format!("    ///\n{}", doc(&draft, 4));
    }
    let mut text = "    ///\n".to_owned();
    if !logic.left.is_empty() {
        text.push_str("    /// What is left, as the plugin did it:\n    ///\n");
        for step in &logic.left {
            let step = comment(step, 6, "///").replace("      /// ", "    ///   ");
            text.push_str(&step.replacen("    ///   ", "    /// - ", 1));
        }
        text.push_str("    ///\n");
    }
    let place = logic
        .line
        .map_or_default(|line| format!(" (line {line} of `{}`)", piece.file));
    text + &doc(&format!("It stops here because {}{place}", logic.why), 4)
}

/// A function of the service.
fn function(piece: &Piece) -> String {
    let logic = &piece.logic;
    let declared = piece.caller != Caller::Plugin;
    let mut text = doc(&piece.summary, 4);
    text.push_str(&left(piece));
    if logic.fails {
        text.push_str("    ///\n    /// # Errors\n    ///\n");
        let errors = if logic.errors.is_empty() {
            "`unavailable` when the database fails".to_owned()
        } else {
            logic.errors.join("; ")
        };
        text.push_str(&doc(&errors, 4));
    }
    let nothing = logic.answers == "()";
    if !logic.fails && !logic.awaits && !nothing {
        text.push_str("    #[must_use]\n");
    }
    let mut parameters: Vec<String> = Vec::new();
    if logic.receiver {
        parameters.push("&self".to_owned());
    }
    if logic.actor {
        parameters.push("actor: &Actor".to_owned());
    }
    parameters.extend(logic.takes.iter().map(|t| format!("{}: {}", t.name, t.ty)));
    let mut allowed: Vec<&str> = Vec::new();
    if parameters.len() > 7 {
        allowed.push("clippy::too_many_arguments");
    }
    if logic.takes.iter().filter(|t| t.ty == "bool").count() > 3 {
        allowed.push("clippy::fn_params_excessive_bools");
    }
    if logic.code.lines().count() > 70 {
        allowed.push("clippy::too_many_lines");
    }
    if declared && !logic.code.contains(".await") {
        allowed.push("clippy::unused_async");
    }
    if !allowed.is_empty() {
        text.push_str(&format!(
            "    #[allow({}, reason = \"the plugin did it so\")]\n",
            allowed.join(", ")
        ));
    }
    let answers = match (logic.fails, nothing) {
        (true, _) => format!(" -> Result<{}>", logic.answers),
        (false, true) => String::new(),
        (false, false) => format!(" -> {}", logic.answers),
    };
    text + &format!(
        "    pub {}fn {}({}){answers} {{\n{}}}\n\n",
        if logic.awaits { "async " } else { "" },
        piece.name,
        parameters.join(", "),
        logic.code
    )
}

/// What the functions ask the settings for.
fn ask_settings(model: &Model, uses: &mut Vec<&str>, body: &mut String) {
    if model.settings.is_empty() {
        return;
    }
    uses.push("use kampus_settings::Settings;\n");
    uses.push("use serde_json::Value;\n");
    for (function, about, ty, read) in [
        (
            "setting_on",
            "Whether a setting is on",
            "bool",
            "as_bool().unwrap_or_default()",
        ),
        (
            "setting_number",
            "The number of a setting",
            "i64",
            "as_i64().unwrap_or_default()",
        ),
        (
            "setting_text",
            "The text of a setting",
            "String",
            "as_str().unwrap_or_default().to_owned()",
        ),
    ] {
        if model
            .pieces
            .iter()
            .any(|p| p.logic.code.contains(&format!("self.{function}(")))
        {
            body.push_str(&format!(
                "\n    /// {about} in a scope.\n    ///\n    /// # Errors\n    ///\n    /// `not_found` for an unknown \
                 scope.\n    pub async fn {function}(&self, key: &str, scope: ScopeId) -> Result<{ty}> {{\n        \
                 Ok(self.setting(key, scope).await?.{read})\n    }}\n"
            ));
        }
    }
    body.push_str(
        "\n    /// The value of a setting in a scope, with that of what holds it when it has none.\n    ///\n    /// # \
         Errors\n    ///\n    /// `not_found` for an unknown scope.\n    pub async fn setting(&self, key: &str, scope: \
         ScopeId) -> Result<Value> {\n        Ok(Settings::new(self.db.clone(), self.access.clone()).resolve(key, \
         scope).await?.value)\n    }\n",
    );
}

/// What the functions ask the events for.
fn ask_events(model: &Model, uses: &mut Vec<&str>, body: &mut String) {
    if model.events.is_empty() {
        return;
    }
    if model
        .pieces
        .iter()
        .any(|p| p.logic.code.contains("self.publish("))
    {
        body.push_str(
            "\n    /// Publishes an event with nothing else that has to go with it.\n    ///\n    /// # Errors\n    ///\n    \
             /// `validation` for an event the plugin does not declare or a payload without its fields.\n    pub async fn \
             publish(&self, event: Publish<'_>) -> Result<()> {\n        let mut tx = self.db.begin().await?;\n        \
             self.publish_in(&mut tx, event).await?;\n        tx.commit().await.map_err(kampus_db::classify)\n    }\n",
        );
    }
    uses.push("use kampus_events::{Events, Publish};\n");
    body.push_str(
        "\n    /// Publishes an event with the change it tells: with the transaction of the change, or not at all.\n    \
         ///\n    /// # Errors\n    ///\n    /// `validation` for an event the plugin does not declare or a payload without \
         its fields.\n    pub async fn publish_in(&self, conn: &mut PgConnection, event: Publish<'_>) -> Result<()> {\n        \
         Events::new(self.db.clone()).publish_in(conn, event).await.map(drop)\n    }\n",
    );
    uses.push("use sqlx::PgConnection;\n");
}

/// Writes `src/support`: what the functions of the service ask Kampus for, by the identifiers they have.
fn support(files: &mut Crate<'_>) {
    let model = files.model;
    let component = &model.identity.component;
    let service = &model.identity.service;
    let mut body = String::new();
    let mut uses: Vec<&str> = vec![
        "use kampus_access::{Actor, ScopeId};\n",
        "use kampus_common::{Error, Result, Timestamp};\n",
    ];
    body.push_str(&format!(
        "    /// The present.\n    #[must_use]\n    pub fn now(&self) -> Timestamp {{\n        self.clock.now()\n    }}\n\n    /// \
         The scope of the whole campus of an installation: its platform.\n    ///\n    /// # Errors\n    ///\n    /// `not_found` \
         (`{component}.platform_missing`) before the installation has one.\n    pub async fn platform(&self) -> Result<ScopeId> \
         {{\n        self.access.platform().await?.ok_or_else(|| Error::not_found(\"{component}.platform_missing\"))\n    \
         }}\n\n    /// Fails unless somebody may do something in a scope.\n    ///\n    /// # Errors\n    ///\n    /// \
         `permission_denied` without the permission.\n    pub async fn require(&self, actor: &Actor, permission: &str, scope: \
         ScopeId) -> Result<()> {{\n        self.access.require(actor, permission, scope).await\n    }}\n\n    /// Whether \
         somebody may do something in a scope.\n    ///\n    /// # Errors\n    ///\n    /// `unavailable` when the database \
         fails.\n    pub async fn may(&self, actor: &Actor, permission: &str, scope: ScopeId) -> Result<bool> {{\n        \
         Ok(self.access.check(actor, permission, scope).await?.allowed)\n    }}\n"
    ));
    if model.needs_courses() {
        uses.push("use kampus_courses::CourseId;\n");
        uses.push("use kampus_access::PrincipalId;\n");
        uses.push("use uuid::Uuid;\n");
        body.push_str(&
            "\n    /// The scope of a course.\n    ///\n    /// # Errors\n    ///\n    /// `not_found` for an unknown course.\n    \
             pub async fn course_scope(&self, course: Uuid) -> Result<ScopeId> {\n        \
             Ok(self.courses.course(CourseId::from_uuid(course)).await?.scope)\n    }\n\n    /// Whether somebody takes part in a \
             course.\n    ///\n    /// # Errors\n    ///\n    /// `unavailable` when the database fails.\n    pub async fn \
             takes_part(&self, course: Uuid, account: Uuid) -> Result<bool> {\n        \
             self.courses.takes_part(CourseId::from_uuid(course), PrincipalId::from_uuid(account)).await\n    }\n\n    /// Fails unless \
             somebody is let into the course of a scope.\n    ///\n    /// # Errors\n    ///\n    /// `permission_denied` for who is \
             not.\n    pub async fn enter(&self, actor: &Actor, scope: ScopeId) -> Result<()> {\n        if \
             self.courses.enters(actor, scope).await? {\n            Ok(())\n        } else {\n            \
             Err(Error::permission_denied(\"COMPONENT.not_let_in\"))\n        }\n    }\n"
                .replace("COMPONENT", component),
        );
    }
    ask_settings(model, &mut uses, &mut body);
    if !model.notifications.is_empty() {
        uses.push("use kampus_access::PrincipalId;\n");
        uses.push("use serde_json::Value;\n");
        uses.push("use uuid::Uuid;\n");
        body.push_str(
            "\n    /// Tells a person something, once for each cause.\n    ///\n    /// # Errors\n    ///\n    /// `validation` for \
             a type the plugin does not declare.\n    pub async fn tell(&self, code: &str, account: Uuid, payload: Value, cause: \
             &str) -> Result<()> {\n        self.notify.notify(code, PrincipalId::from_uuid(account), payload, \
             Some(cause)).await.map(drop)\n    }\n",
        );
    }
    ask_events(model, &mut uses, &mut body);
    if !model.caches.is_empty() {
        uses.push("use bytes::Bytes;\n");
        body.push_str(
            "\n    /// What a cache keeps under a key.\n    ///\n    /// # Errors\n    ///\n    /// `unavailable` when the cache \
             fails.\n    pub async fn kept(&self, place: Kept, key: &str) -> Result<Option<Bytes>> {\n        \
             self.cache.get(place.namespace, key).await\n    }\n\n    /// Keeps something in a cache.\n    ///\n    /// # \
             Errors\n    ///\n    /// `unavailable` when the cache fails.\n    pub async fn keep(&self, place: Kept, key: &str, \
             value: Bytes) -> Result<()> {\n        self.cache.set(place.namespace, key, value, place.lasts).await\n    }\n\n    \
             /// Forgets what a cache keeps under a key.\n    ///\n    /// # Errors\n    ///\n    /// `unavailable` when the cache \
             fails.\n    pub async fn forget(&self, place: Kept, key: &str) -> Result<()> {\n        \
             self.cache.delete(place.namespace, key).await\n    }\n",
        );
    }
    let kept = if model.caches.is_empty() {
        ""
    } else {
        "use crate::settings::caches::Kept;\n"
    };
    let mut helpers = String::new();
    for (name, code) in SUPPORT {
        if model.pieces.iter().any(|p| used(&p.logic.code, name)) {
            helpers.push_str(&code.replace("COMPONENT", component));
        }
    }
    let kept = if helpers.contains("&Event") {
        format!("use kampus_module::Event;\n{kept}")
    } else {
        kept.to_owned()
    };
    for (import, mark) in [
        ("use serde_json::Value;\n", "Value::"),
        ("use uuid::Uuid;\n", "Uuid"),
    ] {
        if helpers.contains(mark) {
            uses.push(import);
        }
    }
    uses.sort_unstable();
    uses.dedup();
    let uses = uses.concat().replace(
        "use kampus_access::PrincipalId;\nuse kampus_access::{Actor, ScopeId};\n",
        "use kampus_access::{Actor, PrincipalId, ScopeId};\n",
    );
    files.rust(
        "src/support/mod.rs",
        "What the functions of the plugin ask Kampus for",
        &format!("{uses}\n{kept}use crate::{service};\n\n{helpers}impl {service} {{\n{body}}}\n"),
    );
}

/// Writes `src/privacy/mod.rs`.
fn privacy(files: &mut Crate<'_>) {
    let model = files.model;
    let component = &model.identity.component;
    let service = &model.identity.service;
    let mut declared = String::new();
    let mut handlers = String::new();
    for data in &model.personal {
        let table = &data.table;
        let columns: String = data
            .columns
            .iter()
            .map(|c| format!("({}, {}),", quoted(&c.name), c.deletes))
            .collect();
        declared.push_str(&format!(
            "PrivacyHandlerDeclaration {{ code: {}, purpose: {}, export: export_{table}, erase: erase_{table} }},",
            quoted(&format!("{component}.{table}")),
            quoted(&data.purpose)
        ));
        handlers.push_str(&format!(
            "/// The columns of `{table}` that name a person, and whether the row goes with them.\nconst {0}: &[(&str, bool)] = \
             &[{columns}];\n\n/// Exports the rows of `{table}` that name the person of a request.\nfn export_{table}(run: \
             PrivacyRun<'_>) -> PrivacyFuture<'_> {{\n    Box::pin(async move {{ \
             run.services.service::<{service}>()?.held({1}, {0}, run.account).await }})\n}}\n\n/// Takes the person of a request \
             out of `{table}`.\nfn erase_{table}(run: PrivacyRun<'_>) -> PrivacyFuture<'_> {{\n    Box::pin(async move {{ \
             run.services.service::<{service}>()?.erase({1}, {0}, run.account).await }})\n}}\n\n",
            constant(table),
            quoted(table)
        ));
    }
    files.rust(
        "src/privacy/mod.rs",
        "What the plugin keeps of each person, how it is exported and how it is erased",
        &format!(
            "use kampus_common::Result;\nuse kampus_module::{{PrivacyFuture, PrivacyHandlerDeclaration, PrivacyRun}};\nuse \
             serde_json::{{Value, json}};\nuse uuid::Uuid;\n\nuse crate::{{{service}, sql}};\n\n/// The handlers of this \
             plugin.\npub const HANDLERS: &[PrivacyHandlerDeclaration] = &[{declared}];\n\n{handlers}impl {service} {{\n    /// The \
             rows of a table that name an account in one of some columns, as JSON.\n    ///\n    /// # Errors\n    ///\n    /// \
             `unavailable` when the database fails.\n    pub async fn held(&self, table: &str, columns: &[(&str, bool)], account: \
             Uuid) -> Result<Value> {{\n        let named: Vec<String> = columns.iter().map(|(c, _)| format!(\"t.\\\"{{c}}\\\" = \
             $1\")).collect();\n        let rows: Value = sqlx::query_scalar(sql(format!(\"select \
             coalesce(jsonb_agg(to_jsonb(t)), '[]'::jsonb) from {{}} t where {{}}\", self.table(table), named.join(\" or \
             \"))))\n            .bind(account)\n            .fetch_one(self.db.pool())\n            .await\n            \
             .map_err(kampus_db::classify)?;\n        Ok(json!({{ table: rows }}))\n    }}\n\n    /// Deletes the rows that are of \
             an account, and forgets it in those it only touched; answers how many there were.\n    ///\n    /// # Errors\n    \
             ///\n    /// `unavailable` when the database fails.\n    pub async fn erase(&self, table: &str, columns: &[(&str, \
             bool)], account: Uuid) -> Result<Value> {{\n        let mut tx = self.db.begin().await?;\n        let (mut deleted, mut \
             forgotten) = (0, 0);\n        for (column, deletes) in columns {{\n            let name = self.table(table);\n            \
             let statement = if *deletes {{\n                format!(\"delete from {{name}} where \\\"{{column}}\\\" = $1\")\n            \
             }} else {{\n                format!(\"update {{name}} set \\\"{{column}}\\\" = null where \\\"{{column}}\\\" = \
             $1\")\n            }};\n            let rows = \
             sqlx::query(sql(statement)).bind(account).execute(&mut *tx).await.map_err(kampus_db::classify)?.rows_affected();\n            \
             if *deletes {{\n                deleted += rows;\n            }} else {{\n                forgotten += rows;\n            \
             }}\n        }}\n        tx.commit().await.map_err(kampus_db::classify)?;\n        Ok(json!({{ table: {{ \"deleted\": \
             deleted, \"forgotten\": forgotten }} }}))\n    }}\n}}\n"
        ),
    );
}
