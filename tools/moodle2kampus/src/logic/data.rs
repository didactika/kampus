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

//! What a function reads and changes in the tables of the plugin.

use super::body::{Body, Done, Held, stop};
use super::filter::{Filter, bound};
use super::out::{Out, READS, WRITES};
use super::value::{Absent, Code, Fixed, Seen, Ty, row_type};
use crate::php::{Argument, Expr, ExprKind};

/// The statement of a change.
struct Change<'c> {
    /// Its text, with the table before what is given.
    text: String,
    /// The values.
    filter: &'c Filter,
}

/// How many arguments a call of the database has that are read; what goes after them changes what it does.
fn most(method: &str) -> usize {
    match method {
        "count_records" | "record_exists" | "delete_records" => 2,
        "count_records_select"
        | "record_exists_select"
        | "delete_records_select"
        | "delete_records_list"
        | "get_fieldset"
        | "insert_record"
        | "update_record" => 3,
        "get_record" | "get_field" | "get_fieldset_select" | "set_field" => 4,
        "get_record_select" | "get_field_select" | "set_field_select" => 5,
        "get_records" | "get_recordset" => 6,
        _ => 7,
    }
}

impl Body<'_, '_> {
    /// A call of the database; nothing when what it answers is not a value.
    pub(super) fn database(&mut self, e: &Expr, method: &str, arguments: &[Argument]) -> Done<Code> {
        if arguments.iter().any(|a| a.spread || a.name.is_some()) {
            return stop(
                e,
                "it gives the arguments of a call in a way the converter does not read",
            );
        }
        let at = |position: usize| arguments.get(position).map(|a| &a.value);
        let Some(first) = at(0) else {
            return stop(e, format!("it uses `{method}` of the database"));
        };
        if method.ends_with("_sql") || method == "execute" {
            return stop(e, "it asks the database with a statement of its own");
        }
        if arguments.len() > most(method) {
            return stop(
                e,
                format!("it gives `{method}` something the converter does not read"),
            );
        }
        let table = match self.program.table(self.class, first) {
            Ok(table) => table.name.clone(),
            Err(why) => return stop(e, why),
        };
        let selects = method.ends_with("_select");
        let where_of = |body: &mut Self, position: usize| -> Done<Filter> {
            match (at(position), selects) {
                (None, _) => Ok(Filter::default()),
                (Some(text), true) => body.written(&table, text, at(position + 1), Filter::default()),
                (Some(record), false) => body.filter(record, &table, Filter::default()),
            }
        };
        let after = if selects { 3 } else { 2 };
        let read = match method {
            "get_record" | "get_record_select" => at(after),
            "get_records" | "get_records_select" | "get_recordset" | "get_recordset_select" => at(after + 1),
            "get_records_list" => at(4),
            _ => None,
        };
        if let Some(read) = read {
            self.reads_rows(read, &table)?;
        }
        match method {
            "get_record" | "get_record_select" => {
                let filter = where_of(self, 1)?;
                self.row(e, &table, &filter, at(after + 1))
            }
            "get_records" | "get_records_select" | "get_recordset" | "get_recordset_select" => {
                let filter = where_of(self, 1)?;
                self.rows(e, &table, filter, at(after), [at(after + 2), at(after + 3)])
            }
            "get_records_list" => {
                let filter = self.among(e, &table, at(1), at(2))?;
                self.rows(e, &table, filter, at(3), [at(5), at(6)])
            }
            "get_field" | "get_field_select" => {
                let filter = where_of(self, 2)?;
                self.field(e, &table, at(1), &filter, at(after + 1))
            }
            "get_fieldset" | "get_fieldset_select" => {
                let filter = where_of(self, 2)?;
                self.column_of(e, &table, at(1), &filter)
            }
            "record_exists" | "record_exists_select" => {
                let filter = where_of(self, 1)?;
                Ok(Self::asked(&table, "exists (select 1", ")", "bool", &filter, Ty::Bool).exact())
            }
            "count_records" | "count_records_select" => {
                let filter = where_of(self, 1)?;
                Ok(Self::asked(&table, "count(*)", "", "i64", &filter, Ty::Int).exact())
            }
            "insert_record" | "update_record" | "set_field" | "set_field_select" => {
                self.written_row(e, &table, method, arguments)
            }
            "delete_records" | "delete_records_select" | "delete_records_list" => {
                let filter = if method.ends_with("_list") {
                    self.among(e, &table, at(1), at(2))?
                } else {
                    where_of(self, 1)?
                };
                let text = format!("delete from {{}}{}", filter.clause());
                let filter = &filter;
                self.change(e, &table, &Change { text, filter })
            }
            _ => stop(e, format!("it uses `{method}` of the database")),
        }
    }

    /// Stops when the columns a call reads are not those of the table with the identifier the first one, whose values are
    /// the keys of the list.
    fn reads_rows(&self, read: &Expr, table: &str) -> Done<()> {
        let Some(Fixed::Text(columns)) = self.program.fixed(self.class, read) else {
            return stop(read, "the columns it reads are worked out while the code runs");
        };
        let mut names = columns.split(',').map(str::trim);
        let first = names.next().unwrap_or_default();
        if first == "*" && names.next().is_none()
            || first == "id" && names.all(|name| self.program.column(table, name).is_some())
        {
            Ok(())
        } else {
            stop(
                read,
                "the columns it reads are not those of a row with its identifier",
            )
        }
    }

    /// A call of the database that adds a row or changes some.
    fn written_row(&mut self, e: &Expr, table: &str, method: &str, arguments: &[Argument]) -> Done<Code> {
        let at = |position: usize| arguments.get(position).map(|a| &a.value);
        let Some(given) = at(1) else {
            return stop(e, "it changes a row without its values");
        };
        match method {
            "insert_record" => {
                let answers = match at(2).map(|a| self.program.fixed(self.class, a)) {
                    None | Some(Some(Fixed::Bool(true))) => true,
                    Some(Some(Fixed::Bool(false))) => false,
                    _ => return stop(e, "what adding a row answers is worked out while the code runs"),
                };
                self.insert(e, table, given, answers)
            }
            "update_record" => self.update(e, table, given),
            _ => {
                let Some(value) = at(2) else {
                    return stop(e, "it changes a column without its value");
                };
                let selects = method.ends_with("_select");
                let values = at(4).filter(|_| selects);
                self.set_field(e, table, (given, value), at(3), values, selects)
            }
        }
    }

    /// The rows whose column is one of a list.
    fn among(&mut self, e: &Expr, table: &str, column: Option<&Expr>, values: Option<&Expr>) -> Done<Filter> {
        let (Some(column), Some(values)) = (column, values) else {
            return stop(e, "it looks for rows without saying which");
        };
        let (name, ty) = self.column_named(column, table)?;
        let inner = match ty {
            Ty::Opt(inner) => *inner,
            other => other,
        };
        let list = self.value(values)?;
        if list.ty != Ty::List(Box::new(inner)) {
            return stop(
                values,
                format!("it looks for {} in a column of `{table}`", list.ty.words()),
            );
        }
        let mut filter = Filter::default();
        let place = filter.take(&list);
        filter.text = format!("{name} = any({place})");
        Ok(filter)
    }

    /// A column an expression names.
    fn column_named(&self, e: &Expr, table: &str) -> Done<(String, Ty)> {
        let Some(Fixed::Text(name)) = self.program.fixed(self.class, e) else {
            return stop(e, "the column is worked out while the code runs");
        };
        self.program.column(table, name.trim()).map_or_else(
            || stop(e, format!("`{name}` is not a column of `{table}` any more")),
            Ok,
        )
    }

    /// Whether a call says that what it looks for has to be there.
    fn has_to_be(e: &Expr, strictness: Option<&Expr>) -> Done<bool> {
        match strictness.map(|s| &s.kind) {
            None => Ok(false),
            Some(ExprKind::Const(name)) if name == "MUST_EXIST" => Ok(true),
            Some(ExprKind::Const(name)) if name == "IGNORE_MISSING" || name == "IGNORE_MULTIPLE" => Ok(false),
            Some(_) => stop(
                e,
                "whether a row has to be there is worked out while the code runs",
            ),
        }
    }

    /// The end of a call for something that has to be there.
    fn or_fail(&mut self, table: &str) -> String {
        let code = format!("{}.{table}_missing", self.program.component());
        self.errors
            .insert(format!("`not_found` (`{code}`) when it is not there"));
        format!(".ok_or_else(|| Error::not_found({code:?}))?")
    }

    /// One row.
    fn row(&mut self, _: &Expr, table: &str, filter: &Filter, strictness: Option<&Expr>) -> Done<Code> {
        let must = match strictness {
            Some(s) => Self::has_to_be(s, strictness)?,
            None => false,
        };
        let row = row_type(table);
        let (limit, fetches) = self.at_most_one(table, filter, must);
        let text = format!(
            "sqlx::query_as::<_, {row}>(sql(format!(\"select {{}} from {{}}{}{limit}\", {row}::COLUMNS, \
             self.table({table:?})))){}.{fetches}({READS}).await.map_err(kampus_db::classify)?",
            filter.clause(),
            filter.binds()
        );
        let row = Ty::Row(table.to_owned());
        let seen = Seen {
            absent: Absent::False,
            lone: true,
            ..Seen::default()
        };
        Ok(if must {
            let text = self.only_one(text, fetches);
            let seen = Seen {
                absent: Absent::Never,
                ..seen
            };
            Code::free(text + &self.or_fail(table), row).with(seen)
        } else {
            Code::free(text, Ty::Opt(Box::new(row))).with(seen)
        })
    }

    /// How one row is read: when several may be found, the first one, or two of them to refuse them where there has to be
    /// one.
    fn at_most_one(&self, table: &str, filter: &Filter, must: bool) -> (&'static str, &'static str) {
        if self.program.is_one(table, &filter.one) {
            ("", "fetch_optional")
        } else if must {
            (" order by id limit 2", "fetch_all")
        } else {
            (" order by id limit 1", "fetch_optional")
        }
    }

    /// What was found, refused when there are several.
    fn only_one(&mut self, text: String, fetches: &str) -> String {
        if fetches != "fetch_all" {
            return text;
        }
        let code = format!("{}.several_rows", self.program.component());
        self.errors
            .insert(format!("`conflict` (`{code}`) when there are several"));
        format!("only({text})?")
    }

    /// Several rows.
    fn rows(
        &mut self,
        e: &Expr,
        table: &str,
        mut filter: Filter,
        sort: Option<&Expr>,
        page: [Option<&Expr>; 2],
    ) -> Done<Code> {
        let order = self.order(sort, table)?;
        let clause = filter.clause();
        let mut limits = String::new();
        for (word, value) in [("limit", page[1]), ("offset", page[0])] {
            let Some(value) = value else { continue };
            let code = self.value(value)?;
            match (&code.fixed, &code.ty) {
                (Some(Fixed::Int(0)), _) => {}
                (Some(Fixed::Int(number)), _) => limits.push_str(&format!(" {word} {number}")),
                (None, Ty::Int) => {
                    let place = filter.take(&code);
                    limits.push_str(&if word == "limit" {
                        format!(" limit nullif({place}, 0)")
                    } else {
                        format!(" {word} {place}")
                    });
                }
                _ => return stop(e, "how many rows it reads is not a number"),
            }
        }
        let row = row_type(table);
        Ok(Code::free(
            format!(
                "sqlx::query_as::<_, {row}>(sql(format!(\"select {{}} from {{}}{clause} order by {order}{limits}\", \
                 {row}::COLUMNS, self.table({table:?})))){}.fetch_all({READS}).await.map_err(kampus_db::classify)?",
                filter.binds()
            ),
            Ty::List(Box::new(Ty::Row(table.to_owned()))),
        )
        .with(Seen {
            keyed: true,
            lone: true,
            ..Seen::default()
        }))
    }

    /// One value the database works out.
    fn asked(table: &str, what: &str, end: &str, ty: &str, filter: &Filter, answers: Ty) -> Code {
        let text = format!(
            "sqlx::query_scalar::<_, {ty}>(sql(format!(\"select {what} from {{}}{}{end}\", \
             self.table({table:?})))){}.fetch_one({READS}).await.map_err(kampus_db::classify)?",
            filter.clause(),
            filter.binds()
        );
        Code::free(text, answers)
    }

    /// A column as it is read: its text in the statement, its type and what makes a value of it.
    fn read_column(name: &str, ty: &Ty) -> (String, &'static str, bool) {
        let inner = match ty {
            Ty::Opt(inner) => inner,
            other => other,
        };
        match inner {
            Ty::Int => (format!("{name}::bigint"), "i64", false),
            Ty::Uuid => (name.to_owned(), "Uuid", false),
            Ty::Bool => (name.to_owned(), "bool", false),
            Ty::Decimal => (name.to_owned(), "Decimal", false),
            Ty::Instant => (name.to_owned(), "sqlx::types::time::OffsetDateTime", true),
            _ => (name.to_owned(), "String", false),
        }
    }

    /// A column of one row.
    fn field(
        &mut self,
        e: &Expr,
        table: &str,
        column: Option<&Expr>,
        filter: &Filter,
        strictness: Option<&Expr>,
    ) -> Done<Code> {
        let Some(column) = column else {
            return stop(e, "it reads a column without saying which");
        };
        let (name, ty) = self.column_named(column, table)?;
        let must = match strictness {
            Some(s) => Self::has_to_be(s, strictness)?,
            None => false,
        };
        let had = self.column_seen(column, table);
        let seen = if must {
            had
        } else {
            Seen {
                absent: had.absent.or(Absent::False),
                ..had
            }
        };
        let (read, rust, instant) = Self::read_column(&name, &ty);
        let optional = matches!(ty, Ty::Opt(_));
        let held = if optional {
            format!("Option<{rust}>")
        } else {
            rust.to_owned()
        };
        let (limit, fetches) = self.at_most_one(table, filter, must);
        let mut text = format!(
            "sqlx::query_scalar::<_, {held}>(sql(format!(\"select {read} from {{}}{}{limit}\", \
             self.table({table:?})))){}.{fetches}({READS}).await.map_err(kampus_db::classify)?",
            filter.clause(),
            filter.binds()
        );
        if must {
            text = self.only_one(text, fetches);
            text.push_str(&self.or_fail(table));
        } else if optional {
            text.push_str(".flatten()");
        }
        if instant {
            text = if must && !optional {
                format!("Timestamp::from_offset_date_time({text})")
            } else {
                text + ".map(Timestamp::from_offset_date_time)"
            };
        }
        let ty = match ty {
            Ty::Opt(_) => ty,
            other if must => other,
            other => Ty::Opt(Box::new(other)),
        };
        Ok(Code::free(text, ty).with(seen))
    }

    /// What is known of a column an expression names.
    fn column_seen(&self, e: &Expr, table: &str) -> Seen {
        match self.program.fixed(self.class, e) {
            Some(Fixed::Text(name)) => self.program.read(table, name.trim()),
            _ => Seen::default(),
        }
    }

    /// A column of several rows.
    fn column_of(&mut self, e: &Expr, table: &str, column: Option<&Expr>, filter: &Filter) -> Done<Code> {
        let Some(column) = column else {
            return stop(e, "it reads a column without saying which");
        };
        let (name, ty) = self.column_named(column, table)?;
        let (read, rust, instant) = Self::read_column(&name, &ty);
        if instant || matches!(ty, Ty::Opt(_)) {
            return stop(e, "it reads a column whose values may not be there");
        }
        Ok(Code::free(
            format!(
                "sqlx::query_scalar::<_, {rust}>(sql(format!(\"select {read} from {{}}{} order by id\", \
                 self.table({table:?})))){}.fetch_all({READS}).await.map_err(kampus_db::classify)?",
                filter.clause(),
                filter.binds()
            ),
            Ty::List(Box::new(ty)),
        ))
    }

    /// Runs a change; its answer is `true`, as it was.
    fn change(&mut self, e: &Expr, table: &str, change: &Change<'_>) -> Done<Code> {
        self.writes = true;
        let code = format!(
            "sqlx::query(sql(format!({:?}, self.table({table:?})))){}.execute({WRITES}).await.map_err(kampus_db::classify)?",
            change.text,
            change.filter.binds()
        );
        self.push(e, Out::Do(code))?;
        Ok(Code::fixed(Fixed::Bool(true)))
    }

    /// The columns of a record with their values, the identifier apart.
    fn columns(&mut self, e: &Expr, table: &str, held: &Held) -> Done<Vec<(String, Code)>> {
        let Held::Fields(fields) = held else {
            return stop(e, "the values of a row are put together somewhere else");
        };
        if !fields.sure() {
            return stop(e, "the values of a row depend on a condition");
        }
        let mut found: Vec<(String, Code)> = Vec::new();
        for (name, held) in &fields.list {
            let Some((column, _)) = self.program.column(table, name) else {
                continue;
            };
            let code = self.settle(e, held, None)?;
            let code = self.kept_in(e, &code, table, name)?;
            found.push((column, code));
        }
        Ok(found)
    }

    /// Adds a row.
    fn insert(&mut self, e: &Expr, table: &str, record: &Expr, answers: bool) -> Done<Code> {
        let held = self.hold(record, None)?;
        let columns: Vec<(String, Code)> = self
            .columns(record, table, &held)?
            .into_iter()
            .filter(|(name, _)| name != "id")
            .collect();
        if let Some(missing) = self.program.needed(table, &columns) {
            return stop(record, format!("a row of `{table}` is added without `{missing}`"));
        }
        self.writes = true;
        let mut filter = Filter::default();
        let id = if answers {
            let new = Code::free("Uuid::now_v7()", Ty::Uuid);
            self.let_be(e, &format!("{table}_id"), &new)?
        } else {
            Code::free("Uuid::now_v7()", Ty::Uuid)
        };
        let mut names = vec!["id".to_owned()];
        let mut places = vec![filter.take(&id)];
        for (name, code) in &columns {
            names.push(name.clone());
            places.push(match &code.fixed {
                Some(Fixed::Bool(on)) => on.to_string(),
                Some(Fixed::Int(number)) => number.to_string(),
                _ if code.text == "None" => "null".to_owned(),
                _ => filter.take(code),
            });
        }
        let text = format!(
            "insert into {{}} ({}) values ({})",
            names.join(", "),
            places.join(", ")
        );
        self.change(
            e,
            table,
            &Change {
                text,
                filter: &filter,
            },
        )?;
        Ok(if answers {
            id
        } else {
            Code::fixed(Fixed::Bool(true))
        })
    }

    /// Changes a row by its identifier.
    fn update(&mut self, e: &Expr, table: &str, record: &Expr) -> Done<Code> {
        let held = self.hold(record, None)?;
        let (id, columns) = match &held {
            Held::Value(row) if row.ty == Ty::Row(table.to_owned()) => {
                let changed = match &record.kind {
                    ExprKind::Var(php) => self.known.changed.get(php).cloned().unwrap_or_default(),
                    _ => std::collections::BTreeSet::new(),
                };
                if changed.is_empty() {
                    return stop(record, "it writes a row again and what changed is not known");
                }
                let mut columns = Vec::new();
                for name in changed {
                    let ty = self.program.column_now(table, &name).unwrap_or(Ty::Unknown);
                    columns.push((name.clone(), Code::held(format!("{}.{name}", row.piece()), ty)));
                }
                (Code::held(format!("{}.id", row.piece()), Ty::Uuid), columns)
            }
            Held::Fields(_) => {
                let mut columns = self.columns(record, table, &held)?;
                let Some(at) = columns.iter().position(|(name, _)| name == "id") else {
                    return stop(record, "it changes a row without its identifier");
                };
                let (_, id) = columns.remove(at);
                (id, columns)
            }
            _ => return stop(record, "the values of a row are put together somewhere else"),
        };
        if columns.is_empty() {
            return stop(record, "it changes a row and gives it nothing");
        }
        let mut filter = Filter::default();
        let sets = self.sets(&columns, &mut filter);
        let place = filter.take(&id);
        let text = format!("update {{}} set {sets} where id = {place}");
        self.change(
            e,
            table,
            &Change {
                text,
                filter: &filter,
            },
        )
    }

    /// The new values of some columns.
    #[allow(
        clippy::unused_self,
        reason = "it goes with the others that write a statement"
    )]
    fn sets(&self, columns: &[(String, Code)], filter: &mut Filter) -> String {
        columns
            .iter()
            .map(|(name, code)| match &code.fixed {
                Some(Fixed::Bool(on)) => format!("{name} = {on}"),
                Some(Fixed::Int(number)) => format!("{name} = {number}"),
                _ if code.text == "None" => format!("{name} = null"),
                _ => {
                    filter.values.push(bound(code));
                    format!("{name} = ${}", filter.values.len())
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Changes a column of the rows that hold a condition.
    fn set_field(
        &mut self,
        e: &Expr,
        table: &str,
        (column, value): (&Expr, &Expr),
        condition: Option<&Expr>,
        values: Option<&Expr>,
        selects: bool,
    ) -> Done<Code> {
        let (name, ty) = self.column_named(column, table)?;
        let code = self.value_as(value, Some(&ty))?;
        let Some(Fixed::Text(source)) = self.program.fixed(self.class, column) else {
            return stop(column, "the column is worked out while the code runs");
        };
        let code = self.kept_in(value, &code, table, source.trim())?;
        let mut start = Filter::default();
        let sets = self.sets(&[(name, code)], &mut start);
        let filter = match condition {
            None => start,
            Some(text) if selects => self.written(table, text, values, start)?,
            Some(record) => self.filter(record, table, start)?,
        };
        let text = format!("update {{}} set {sets}{}", filter.clause());
        self.change(
            e,
            table,
            &Change {
                text,
                filter: &filter,
            },
        )
    }
}
