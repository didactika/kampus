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

//! An installable plugin: its manifest, its texts and its views as documents. What a campus does not let an installed
//! plugin declare is told to whoever converts, and the component that answers for it is written by a person with the SDK.

use std::fmt::Write as _;

use super::{Options, Written, notice, web};
use crate::model::{
    Column, ColumnDefault, ColumnKind, Element, Model, Note, Setting, SettingKind, Step, Table, name,
};

/// The versions of the SDK a converted plugin works with.
const SDK: &str = "^1.0";

/// The longest name of a table or a column.
const LONGEST_NAME: usize = 40;

/// The most columns of an index.
const INDEXED: usize = 5;

/// The longest text an index takes.
const INDEXED_TEXT: u16 = 500;

/// The longest text a column takes.
const LONGEST_TEXT: u16 = 50_000;

/// Writes the plugin.
pub(super) fn write(model: &Model, options: &Options) -> Written {
    let mut written = Written::default();
    let mut manifest = Manifest {
        model,
        text: notice::marked(model, options, "#"),
        notes: Vec::new(),
        made: Vec::new(),
    };
    manifest.identity(options);
    manifest.capabilities();
    manifest.permissions();
    manifest.settings();
    manifest.events();
    manifest.widget();
    manifest.migrations();
    manifest.left_out();
    written.notes = Note::gathered(manifest.notes);
    written
        .plugin
        .add("kampus-plugin.toml", manifest.text.trim_end().to_owned() + "\n");
    web::strings(model, "strings", &mut written);
    for view in &model.views {
        let mut document = serde_json::to_string_pretty(&view).unwrap_or_default();
        document.push('\n');
        written.beside.add(format!("views/{}.json", view.name), document);
    }
    written
}

/// A text as TOML writes it, which between double quotes is as JSON does.
fn quoted(text: &str) -> String {
    serde_json::Value::from(text).to_string()
}

/// A list of texts as TOML writes it.
fn list<T: AsRef<str>>(texts: impl IntoIterator<Item = T>) -> String {
    let texts: Vec<String> = texts.into_iter().map(|t| quoted(t.as_ref())).collect();
    format!("[{}]", texts.join(", "))
}

/// A text on one line, as long as a manifest takes.
fn line(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    quoted(&words.join(" ").chars().take(500).collect::<String>())
}

/// The manifest as it is written.
struct Manifest<'m> {
    /// The model.
    model: &'m Model,
    /// What is written.
    text: String,
    /// What there is to know.
    notes: Vec<Note>,
    /// The tables written so far.
    made: Vec<String>,
}

impl Manifest<'_> {
    /// Adds a line.
    fn line(&mut self, line: &str) {
        self.text.push_str(line);
        self.text.push('\n');
    }

    /// Says something about the manifest.
    fn tell(&mut self, text: impl Into<String>) {
        self.notes.push(Note::to_do("kampus-plugin.toml", 0, text.into()));
    }

    /// Says of something what is true of others as well.
    fn tell_of(&mut self, text: &str, thing: impl Into<String>) {
        self.notes
            .push(Note::to_do("kampus-plugin.toml", 0, text).of(thing));
    }

    /// Who the plugin is.
    fn identity(&mut self, options: &Options) {
        let identity = &self.model.identity;
        let short: String = identity.name.chars().take(32).collect();
        for part in [
            "[plugin]".to_owned(),
            format!(
                "id = {}",
                quoted(&format!("{}.{}", options.publisher, identity.component))
            ),
            format!("type = {}", quoted(identity.kind)),
            format!("name = {}", quoted(&short)),
            format!("version = {}", quoted(&identity.version)),
            format!("publisher = {}", quoted(&options.publisher)),
            format!("sdk = {}", quoted(SDK)),
            format!("license = {}", quoted(&identity.license)),
            format!("summary = {}", line(&identity.summary)),
            String::new(),
        ] {
            self.line(&part);
        }
        if !matches!(identity.kind, "local" | "widget") {
            self.tell(format!(
                "A campus does not install plugins of the type {} yet: convert it as a native one, or wait for that type.",
                identity.kind
            ));
        }
    }

    /// What it asks the campus for.
    fn capabilities(&mut self) {
        let model = self.model;
        let mut asked: Vec<(&str, String)> = Vec::new();
        if !model.tables.is_empty() {
            let tables: Vec<String> = model.tables.iter().map(|t| t.name.replace('_', " ")).collect();
            asked.push(("storage", format!("Keeps its own data: {}.", tables.join(", "))));
        }
        if !model.events.is_empty() {
            asked.push(("events", "Tells the campus what happens in it.".to_owned()));
        }
        if !model.jobs.is_empty() {
            let jobs: Vec<String> = model.jobs.iter().map(|j| j.name.replace('_', " ")).collect();
            asked.push(("jobs", format!("Works in the background: {}.", jobs.join(", "))));
        }
        if !model.listeners.is_empty() {
            asked.push(("listen", "Works on what happens in the campus.".to_owned()));
        }
        if model.needs_courses() {
            asked.push((
                "read:courses",
                "Shows its data beside the courses it is of.".to_owned(),
            ));
        }
        if !model.personal.is_empty() {
            asked.push((
                "read:people",
                "Shows the names of the people its data is of.".to_owned(),
            ));
        }
        if asked.is_empty() {
            return;
        }
        self.line("[capabilities]");
        for (code, reason) in asked {
            let code = if code.contains(':') {
                quoted(code)
            } else {
                code.to_owned()
            };
            self.line(&format!("{code} = {}", line(&reason)));
        }
        self.line("");
    }

    /// Its permissions.
    fn permissions(&mut self) {
        for permission in &self.model.permissions {
            let risks = permission.risks.iter().map(|r| name::snake(r));
            let roles = permission
                .roles
                .iter()
                .filter(|(_, value)| *value == "Allow")
                .map(|(role, _)| role);
            let text = format!(
                "[[permissions]]\nname = {}\nkind = \"{}\"\nrisks = {}\nlowest = \"{}\"\nroles = {}\n",
                quoted(&permission.name),
                if permission.writes { "write" } else { "read" },
                list(risks),
                permission.lowest,
                list(roles),
            );
            self.line(&text);
            if permission.roles.iter().any(|(_, value)| *value != "Allow") {
                self.tell_of(
                    "These permissions were denied to a role: an installed plugin only says who holds them, so whoever manages the \
                     campus denies them.",
                    permission.name.clone(),
                );
            }
        }
    }

    /// The settings a campus gives it.
    fn settings(&mut self) {
        for setting in &self.model.settings {
            let text = format!("[[settings]]\n{}levels = [\"campus\"]\n", setting_lines(setting));
            self.line(&text);
        }
    }

    /// What it publishes, what it listens to and what it does in the background.
    fn events(&mut self) {
        let model = self.model;
        for event in &model.events {
            let text = format!(
                "[[events]]\nname = {}\nsummary = {}\nfields = {}\npersonal = {}\naudited = {}\n",
                quoted(&event.name),
                line(&event.summary),
                list(&event.fields),
                list(&event.personal),
                event.audited
            );
            self.line(&text);
        }
        let mut heard: Vec<&str> = model.listeners.iter().map(|l| l.event.as_str()).collect();
        heard.sort_unstable();
        heard.dedup();
        for event in heard {
            self.line(&format!("[[listeners]]\nevent = {}\n", quoted(event)));
        }
        for job in &model.jobs {
            let mut text = format!(
                "[[jobs]]\nname = {}\nsummary = {}\n",
                quoted(&job.name),
                line(&job.summary)
            );
            if let Some(schedule) = &job.schedule {
                let _ = writeln!(text, "schedule = {}", quoted(&spaced(schedule)));
            }
            self.line(&text);
        }
        if model.jobs.iter().any(|j| j.schedule.is_some()) {
            self.tell("The schedules of an installed plugin are in UTC, and at least five minutes apart: check their hours.");
        }
    }

    /// The widget.
    fn widget(&mut self) {
        let Some(shown) = self
            .model
            .shown
            .as_ref()
            .filter(|_| self.model.identity.kind == "widget")
        else {
            return;
        };
        self.line(&format!("[widget]\nsingle = {}\n", shown.single));
        for page in &shown.pages {
            self.line(&format!(
                "[[widget.sizes]]\npage = {}\nmin = [2, 2]\ndefault = [4, 2]\nmax = [12, 2]\nresize = \"horizontal\"\n\
                 grows = true\n",
                quoted(page)
            ));
        }
        for field in &shown.fields {
            let text = matches!(
                field.kind,
                SettingKind::Text { .. } | SettingKind::RichText { .. } | SettingKind::Content { .. }
            );
            self.line(&format!(
                "[[widget.settings]]\n{}translatable = {text}\n",
                setting_lines(field)
            ));
        }
    }

    /// Its tables, as the steps that leave them.
    fn migrations(&mut self) {
        let model = self.model;
        if !model.tables.is_empty() {
            self.line("[[migrations]]\nname = \"the tables of the plugin\"\n");
            for table in &model.tables {
                self.table(table);
            }
        }
        for step in &model.steps {
            self.step(step);
        }
    }

    /// A step after the first.
    fn step(&mut self, step: &Step) {
        self.line(&format!("[[migrations]]\nname = {}", quoted(&step.name)));
        let list_of = |name: &str, items: &[String]| {
            if items.is_empty() {
                String::new()
            } else {
                format!("{name} = [\n    {},\n]\n", items.join(",\n    "))
            }
        };
        let columns: Vec<String> = step
            .columns
            .iter()
            .filter_map(|(table, column)| {
                let column = self.column(table, column)?;
                Some(format!("{{ table = {}, column = {column} }}", quoted(table)))
            })
            .collect();
        let indexes: Vec<String> = step
            .indexes
            .iter()
            .map(|(table, columns)| format!("{{ table = {}, columns = {} }}", quoted(table), list(columns)))
            .collect();
        self.line(&(list_of("columns", &columns) + &list_of("indexes", &indexes)));
        for table in &step.tables {
            self.table(table);
        }
    }

    /// A table.
    fn table(&mut self, table: &Table) {
        if table.name.len() > LONGEST_NAME {
            self.tell(format!(
                "The name of the table {} is too long: 40 letters at most.",
                table.name
            ));
        }
        let columns: Vec<String> = table
            .columns
            .iter()
            .filter_map(|c| self.column(&table.name, c))
            .collect();
        self.made.push(table.name.clone());
        let found_by = |columns: &Vec<String>| {
            columns.len() <= INDEXED
                && columns.iter().all(|c| {
                    table.column(c).is_none_or(|c| match c.kind {
                        ColumnKind::Varchar { max } => max <= INDEXED_TEXT,
                        ColumnKind::Text { .. } | ColumnKind::Bytes => false,
                        _ => true,
                    })
                })
        };
        for lost in table.unique.iter().chain(&table.indexes).filter(|c| !found_by(c)) {
            self.tell(format!(
                "The table {} was looked up by {} at once, and an installed plugin has indexes of five columns at most, \
                 none of them a long text: it is left out.",
                table.name,
                lost.join(", ")
            ));
        }
        let sets =
            |sets: &[Vec<String>]| -> Vec<String> { sets.iter().filter(|s| found_by(s)).map(list).collect() };
        let mut text = format!(
            "[[migrations.tables]]\nname = {}\nkey = [\"id\"]\n",
            quoted(&table.name)
        );
        for (part, sets) in [("unique", sets(&table.unique)), ("indexes", sets(&table.indexes))] {
            if !sets.is_empty() {
                let _ = writeln!(text, "{part} = [{}]", sets.join(", "));
            }
        }
        let _ = writeln!(text, "columns = [\n    {},\n]", columns.join(",\n    "));
        self.line(&text);
    }

    /// A column; none when a manifest has no kind for it.
    fn column(&mut self, table: &str, column: &Column) -> Option<String> {
        let whole = format!("{table}.{}", column.name);
        if column.name.len() > LONGEST_NAME {
            self.tell(format!(
                "The name of the column {whole} is too long: 40 letters at most."
            ));
        }
        let mut parts = vec![format!("name = {}", quoted(&column.name))];
        let mut own = None;
        let kind = match (&column.reference, &column.kind) {
            (Some(reference), _) => match (reference.module, reference.table.as_str()) {
                (Some("identity"), "account") => "account",
                (Some("courses"), "course") => "course",
                (Some("activities"), "course_module") => "course_module",
                (Some("access"), "scope") => "scope",
                (Some(module), table) => {
                    self.tell_of(
                        "These refer to what an installed plugin cannot refer to: they keep the identifier alone, and have to \
                         forget it when what it names goes.",
                        format!("{whole}: {module}.{table}"),
                    );
                    "uuid"
                }
                (None, table) => {
                    if self.made.iter().any(|made| made == table) {
                        own = Some(table.to_owned());
                    } else {
                        self.tell_of(
                            "These refer to a table that is not there before them, and an installed plugin only refers to one \
                             that is: the component checks what they name.",
                            format!("{whole}: {table}"),
                        );
                    }
                    if !reference.cascade {
                        self.tell_of(
                            "These rows go with what they name: the plugin only forgot it, and an installed one cannot say so.",
                            format!("{whole}: {table}"),
                        );
                    }
                    "uuid"
                }
            },
            (None, ColumnKind::Uuid) => "uuid",
            (None, ColumnKind::Varchar { .. } | ColumnKind::Text { .. }) => "text",
            (None, ColumnKind::Integer { .. }) => "integer",
            (None, ColumnKind::Decimal { scale, .. }) => {
                if *scale > 4 {
                    self.tell_of(
                        "These had more decimals than the four an installed plugin keeps.",
                        format!("{whole}: {scale}"),
                    );
                }
                "decimal"
            }
            (None, ColumnKind::Boolean) => "boolean",
            (None, ColumnKind::Timestamp) => "timestamp",
            (None, ColumnKind::Bytes) => {
                self.tell_of(
                    "These keep bytes, which an installed plugin keeps as a file: they are left out.",
                    whole,
                );
                return None;
            }
        };
        parts.push(format!("type = \"{kind}\""));
        match &column.kind {
            ColumnKind::Varchar { max } if *max != 255 => parts.push(format!("max = {max}")),
            ColumnKind::Text { .. } => parts.push(format!("max = {LONGEST_TEXT}")),
            _ => {}
        }
        if column.nullable {
            parts.push("optional = true".to_owned());
        }
        parts.extend(self.default_of(column, &whole));
        if let Some(own) = own {
            parts.push(format!("references = {}", quoted(&own)));
        }
        Some(format!("{{ {} }}", parts.join(", ")))
    }

    /// The default of a column, when a manifest has a way to say it.
    fn default_of(&mut self, column: &Column, whole: &str) -> Option<String> {
        let fits = match &column.kind {
            ColumnKind::Boolean => matches!(column.default, Some(ColumnDefault::Bool(_))),
            ColumnKind::Integer { .. } => matches!(column.default, Some(ColumnDefault::Int(_))),
            ColumnKind::Varchar { .. } | ColumnKind::Text { .. } => {
                matches!(column.default, Some(ColumnDefault::Text(_)))
            }
            _ => matches!(column.default, Some(ColumnDefault::Now)),
        };
        match &column.default {
            None => None,
            Some(ColumnDefault::Bool(_) | ColumnDefault::Int(_) | ColumnDefault::Text(_)) if !fits => {
                self.tell_of(
                    "These had a value by themselves, which an installed plugin only gives to texts, whole numbers and what is \
                     yes or no: the component gives it when it writes a row.",
                    whole.to_owned(),
                );
                None
            }
            Some(ColumnDefault::Bool(value)) => Some(format!("default = {value}")),
            Some(ColumnDefault::Int(value)) => Some(format!("default = {value}")),
            Some(ColumnDefault::Text(value)) => Some(format!("default = {}", quoted(value))),
            Some(ColumnDefault::Now) => {
                self.tell_of(
                "These took the present instant by themselves: the component gives it when it writes a row.",
                whole.to_owned(),
                );
                None
            }
        }
    }

    /// What an installed plugin cannot declare.
    fn left_out(&mut self) {
        let model = self.model;
        if !model.operations.is_empty() {
            let names: Vec<&str> = model.operations.iter().map(|o| o.source.as_str()).collect();
            self.tell(format!(
                "An installed plugin has no operations of its own in the API; its pages and their actions take the place \
                 of: {}.",
                names.join(", ")
            ));
        }
        if !model.notifications.is_empty() {
            let names: Vec<&str> = model.notifications.iter().map(|n| n.name.as_str()).collect();
            self.tell(format!(
                "An installed plugin sends no notifications: publish an event for each of {}, and let a rule of the \
                 campus tell people.",
                names.join(", ")
            ));
        }
        if !model.caches.is_empty() {
            let names: Vec<&str> = model.caches.iter().map(|c| c.name.as_str()).collect();
            self.tell(format!(
                "An installed plugin has no cache: read the data each time in place of {}.",
                names.join(", ")
            ));
        }
        let pages = model
            .views
            .iter()
            .filter(|v| !v.root.iter().all(|e| matches!(e, Element::Pending { .. })))
            .count();
        if model.identity.kind == "local" && pages > 0 {
            self.tell(format!(
                "Declare a page for what people open: the plugin had {pages} views, which are in views/ as documents."
            ));
        }
        self.tell("Write the component that answers for the plugin with the SDK, and put it in the package as component.wasm.");
    }
}

/// A schedule as often as a campus runs one of an installed plugin: every five minutes and no more.
fn spaced(schedule: &str) -> String {
    let (minute, rest) = schedule.split_once(' ').unwrap_or((schedule, "* * * *"));
    let often = minute == "*"
        || minute.contains('-')
        || minute.split(',').count() > 12
        || minute
            .split_once('/')
            .is_some_and(|(_, step)| step.parse::<u8>().is_ok_and(|s| s < 5));
    if often {
        format!("*/5 {rest}")
    } else {
        schedule.to_owned()
    }
}

/// The lines of a setting: its name and its kind.
fn setting_lines(setting: &Setting) -> String {
    let kind = match &setting.kind {
        SettingKind::Boolean { default } => format!("type = \"boolean\"\ndefault = {default}\n"),
        SettingKind::Choice { options, default } => format!(
            "type = \"choice\"\noptions = {}\ndefault = {}\n",
            list(options),
            quoted(default)
        ),
        SettingKind::Integer { min, max, default } | SettingKind::Decimal { min, max, default } => {
            format!("type = \"integer\"\nmin = {min}\nmax = {max}\ndefault = {default}\n")
        }
        SettingKind::Text { max, default } => {
            format!(
                "type = \"text\"\nmax = {}\ndefault = {}\n",
                max.min(&10_000),
                quoted(default)
            )
        }
        SettingKind::Instant => "type = \"text\"\nmax = 40\ndefault = \"\"\n".to_owned(),
        SettingKind::RichText { max } | SettingKind::Content { max } => {
            format!("type = \"rich_text\"\nmax = {}\n", max.min(&100_000))
        }
    };
    format!("name = {}\n{kind}", quoted(&setting.name))
}
