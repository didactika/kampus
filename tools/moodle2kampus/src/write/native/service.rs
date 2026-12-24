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
use super::api::rust_type;
use crate::model::{Caller, Model, Operation, Piece, Shape};
use crate::write::text::{constant, doc, quoted};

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
        body.push_str(&function(model, piece));
    }
    let mut uses = String::new();
    for (import, mark) in [
        ("use kampus_access::Actor;\n", "&Actor"),
        ("use kampus_common::{Result, Timestamp};\n", "Timestamp"),
        ("use kampus_common::Result;\n", "Result<"),
        ("use kampus_module::Event;\n", "&Event"),
        ("use rust_decimal::Decimal;\n", "Decimal"),
        ("use uuid::Uuid;\n", "Uuid"),
    ] {
        let known = import.contains("::Result;") && uses.contains("Timestamp");
        if body.contains(mark) && !known {
            uses.push_str(import);
        }
    }
    let messages = if body.contains("messages::") {
        "use crate::model::messages;\n"
    } else {
        ""
    };
    files.rust(
        &format!("src/service/{module}.rs"),
        &about(module),
        &format!(
            "{uses}\n{messages}use crate::support::waiting;\nuse crate::{service};\n\nimpl {service} {{\n{}}}\n",
            body.trim_end().to_owned() + "\n"
        ),
    );
}

/// The operation a piece answers.
fn operation<'m>(model: &'m Model, piece: &Piece) -> Option<&'m Operation> {
    match &piece.caller {
        Caller::Operation { name } => model.operations.iter().find(|o| o.name == *name),
        _ => None,
    }
}

/// A function of the service.
fn function(model: &Model, piece: &Piece) -> String {
    let (parameters, unused, answers) = match (&piece.caller, operation(model, piece)) {
        (Caller::Listener, _) => (", event: &Event".to_owned(), "event", "()".to_owned()),
        (_, Some(operation)) => {
            let asks = operation.takes != Shape::Nothing;
            (
                if asks {
                    format!(
                        ", actor: &Actor, asked: {}",
                        rust_type(&operation.takes, "messages::")
                    )
                } else {
                    ", actor: &Actor".to_owned()
                },
                if asks { "(actor, asked)" } else { "actor" },
                rust_type(&operation.answers, "messages::"),
            )
        }
        _ => (String::new(), "", "()".to_owned()),
    };
    let ignored = if unused.is_empty() {
        String::new()
    } else {
        format!("let _ = {unused};\n")
    };
    format!(
        "{}    ///\n    /// # Errors\n    ///\n    /// `unavailable` (`{}.not_written`) until somebody writes it.\n    pub async fn \
         {}(&self{parameters}) -> Result<{answers}> {{\n{ignored}waiting({}).await\n}}\n\n",
        doc(&piece.summary, 4),
        model.identity.component,
        piece.name,
        quoted(&piece.source)
    )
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
        body.push_str(
            "\n    /// The scope of a course.\n    ///\n    /// # Errors\n    ///\n    /// `not_found` for an unknown course.\n    \
             pub async fn course_scope(&self, course: Uuid) -> Result<ScopeId> {\n        \
             Ok(self.courses.course(CourseId::from_uuid(course)).await?.scope)\n    }\n\n    /// Whether somebody takes part in a \
             course.\n    ///\n    /// # Errors\n    ///\n    /// `unavailable` when the database fails.\n    pub async fn \
             takes_part(&self, course: Uuid, account: Uuid) -> Result<bool> {\n        \
             self.courses.takes_part(CourseId::from_uuid(course), PrincipalId::from_uuid(account)).await\n    }\n",
        );
    }
    if !model.settings.is_empty() {
        uses.push("use kampus_settings::Settings;\n");
        uses.push("use serde_json::Value;\n");
        body.push_str(
            "\n    /// The value of a setting in a scope, with that of what holds it when it has none.\n    ///\n    /// # \
             Errors\n    ///\n    /// `not_found` for an unknown scope.\n    pub async fn setting(&self, key: &str, scope: \
             ScopeId) -> Result<Value> {\n        Ok(Settings::new(self.db.clone(), self.access.clone()).resolve(key, \
             scope).await?.value)\n    }\n",
        );
    }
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
    if !model.events.is_empty() {
        uses.push("use kampus_events::{Events, Publish};\n");
        body.push_str(
            "\n    /// Publishes an event with the change it tells: with the transaction of the change, or not at all.\n    \
             ///\n    /// # Errors\n    ///\n    /// `validation` for an event the plugin does not declare or a payload without \
             its fields.\n    pub async fn publish_in(&self, conn: &mut PgConnection, event: Publish<'_>) -> Result<()> {\n        \
             Events::new(self.db.clone()).publish_in(conn, event).await.map(drop)\n    }\n",
        );
        uses.push("use sqlx::PgConnection;\n");
    }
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
    uses.sort_unstable();
    uses.dedup();
    let uses = uses.concat().replace(
        "use kampus_access::PrincipalId;\nuse kampus_access::{Actor, ScopeId};\n",
        "use kampus_access::{Actor, PrincipalId, ScopeId};\n",
    );
    let kept = if model.caches.is_empty() {
        ""
    } else {
        "use crate::settings::caches::Kept;\n"
    };
    let waiting = if model.pieces.is_empty() {
        String::new()
    } else {
        format!(
            "/// The answer of a function nobody has written yet, with what it was in the plugin.\npub(crate) fn \
             waiting<T>(source: &str) -> std::future::Ready<Result<T>> {{\n    \
             std::future::ready(Err(Error::unavailable(\"{component}.not_written\").with_param(\"source\", source)))\n}}\n\n"
        )
    };
    files.rust(
        "src/support/mod.rs",
        "What the functions of the plugin ask Kampus for",
        &format!("{uses}\n{kept}use crate::{service};\n\n{waiting}impl {service} {{\n{body}}}\n"),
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
