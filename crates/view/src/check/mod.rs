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
// @package   kampus-view
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a view has to keep to be drawn: how much it holds, what goes where, and addresses that lead where they say.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::element::{Element, List, Pages, Press, Progress, Table};
use crate::form::{Choice, Form, Input};
use crate::{VERSION, View};

/// The most elements of a view, those inside others included.
pub const MAX_ELEMENTS: usize = 5000;

/// The deepest an element may be.
pub const MAX_DEPTH: usize = 6;

/// The longest text, in characters.
pub const MAX_TEXT: usize = 10_000;

/// The longest text that names something, in characters.
const MAX_NAME: usize = 300;

/// The most columns of a table.
const MAX_COLUMNS: usize = 20;

/// The most options of a field.
const MAX_OPTIONS: usize = 500;

/// The largest input of an action, in bytes.
const MAX_INPUT: usize = 4096;

/// Whether an address is a path inside the campus: a browser that read it would go nowhere else.
#[must_use]
pub fn is_path(path: &str) -> bool {
    path.len() <= 2000
        && path.starts_with('/')
        && !path.starts_with("//")
        && !path.contains('\\')
        && !path.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// Whether a link may lead to an address: a path inside the campus, or another site by HTTPS whose name can be read in
/// the address itself.
#[must_use]
pub fn is_place(address: &str) -> bool {
    if is_path(address) {
        return true;
    }
    let Some(rest) = address.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    address.len() <= 2000
        && host.contains('.')
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'))
        && !address.contains('\\')
        && !address.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// Whether an action or a field may be called so: from 1 to 64 letters, digits, `_`, `-` or `.`.
fn is_name(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

/// What a check ends in: where something is wrong, and what.
type Checked = Result<(), String>;

impl View {
    /// Checks that it can be drawn.
    ///
    /// # Errors
    ///
    /// Where the first thing that is wrong is, and what it is, for whoever writes the plugin.
    pub fn check(&self) -> Checked {
        if self.version == 0 || self.version > VERSION {
            return Err(format!(
                "version: {}, and {VERSION} is the last one known",
                self.version
            ));
        }
        if let Some(title) = &self.title {
            named("title", title)?;
        }
        Walk::default().body("body", &self.body, 1)
    }

    /// The files its images show.
    #[must_use]
    pub fn images(&self) -> BTreeSet<&str> {
        let mut files = BTreeSet::new();
        let mut left: Vec<&Element> = self.body.iter().collect();
        while let Some(element) = left.pop() {
            match element {
                Element::Image(image) => drop(files.insert(image.file.as_str())),
                Element::Section(section) => left.extend(&section.body),
                Element::Columns(columns) => left.extend(columns.columns.iter().flatten()),
                _ => {}
            }
        }
        files
    }
}

/// What was seen of a view so far.
#[derive(Default)]
struct Walk {
    /// How many elements.
    elements: usize,
}

impl Walk {
    /// Counts something more.
    fn count(&mut self, at: &str) -> Checked {
        self.elements += 1;
        if self.elements > MAX_ELEMENTS {
            return Err(format!("{at}: more than {MAX_ELEMENTS} elements"));
        }
        Ok(())
    }

    /// Checks elements one under another.
    fn body(&mut self, at: &str, body: &[Element], depth: usize) -> Checked {
        for (n, element) in body.iter().enumerate() {
            self.element(&format!("{at}[{n}]"), element, depth)?;
        }
        Ok(())
    }

    /// Checks elements that go on a line.
    fn line(&mut self, at: &str, line: &[Element], depth: usize) -> Checked {
        for (n, element) in line.iter().enumerate() {
            let at = format!("{at}[{n}]");
            if !element.is_inline() {
                return Err(format!("{at}: this kind does not fit on a line"));
            }
            self.element(&at, element, depth)?;
        }
        Ok(())
    }

    /// Checks an element with what it holds.
    fn element(&mut self, at: &str, element: &Element, depth: usize) -> Checked {
        self.count(at)?;
        if depth > MAX_DEPTH {
            return Err(format!("{at}: deeper than {MAX_DEPTH}"));
        }
        match element {
            Element::Heading(heading) => named(&format!("{at}.text"), &heading.text),
            Element::Text(text) => long(&format!("{at}.text"), &text.text),
            Element::Number(number) => figure(&format!("{at}.value"), number.value),
            Element::Moment(moment) => short(&format!("{at}.at"), &moment.at),
            Element::Day(day) => short(&format!("{at}.on"), &day.on),
            Element::Badge(badge) => named(&format!("{at}.text"), &badge.text),
            Element::Progress(progress) => measure(at, progress),
            Element::Link(link) => {
                named(&format!("{at}.text"), &link.text)?;
                place(&format!("{at}.to"), &link.to)
            }
            Element::Button(button) => {
                named(&format!("{at}.text"), &button.text)?;
                if let Some(confirm) = &button.confirm {
                    named(&format!("{at}.confirm.title"), &confirm.title)?;
                    long(&format!("{at}.confirm.text"), &confirm.text)?;
                }
                press(&format!("{at}.press"), &button.press)
            }
            Element::Row(row) => self.line(&format!("{at}.items"), &row.items, depth + 1),
            Element::Image(image) => {
                short(&format!("{at}.file"), &image.file)?;
                long(&format!("{at}.alt"), &image.alt)
            }
            Element::Notice(notice) => {
                if let Some(title) = &notice.title {
                    named(&format!("{at}.title"), title)?;
                }
                long(&format!("{at}.text"), &notice.text)
            }
            Element::List(list) => self.list(at, list, depth),
            Element::Facts(facts) => {
                for (n, fact) in facts.items.iter().enumerate() {
                    named(&format!("{at}.items[{n}].label"), &fact.label)?;
                    let value = std::slice::from_ref(&fact.value);
                    self.line(&format!("{at}.items[{n}].value"), value, depth + 1)?;
                }
                Ok(())
            }
            Element::Table(table) => self.table(at, table, depth),
            Element::Form(form) => self.form(at, form),
            Element::Section(section) => {
                named(&format!("{at}.title"), &section.title)?;
                long(&format!("{at}.about"), text(section.about.as_ref()))?;
                self.body(&format!("{at}.body"), &section.body, depth + 1)
            }
            Element::Columns(columns) => {
                if !(2..=4).contains(&columns.columns.len()) {
                    return Err(format!("{at}.columns: from 2 to 4"));
                }
                for (n, column) in columns.columns.iter().enumerate() {
                    self.body(&format!("{at}.columns[{n}]"), column, depth + 1)?;
                }
                Ok(())
            }
        }
    }

    /// Checks a list.
    fn list(&mut self, at: &str, list: &List, depth: usize) -> Checked {
        for (n, item) in list.items.iter().enumerate() {
            let at = format!("{at}.items[{n}]");
            self.count(&at)?;
            named(&format!("{at}.text"), &item.text)?;
            long(&format!("{at}.about"), text(item.about.as_ref()))?;
            if let Some(to) = &item.to {
                place(&format!("{at}.to"), to)?;
            }
            self.line(&format!("{at}.end"), &item.end, depth + 1)?;
        }
        long(&format!("{at}.empty"), text(list.empty.as_ref()))?;
        pages(at, list.pages.as_ref())
    }

    /// Checks a table.
    fn table(&mut self, at: &str, table: &Table, depth: usize) -> Checked {
        named(&format!("{at}.label"), &table.label)?;
        if !(1..=MAX_COLUMNS).contains(&table.columns.len()) {
            return Err(format!("{at}.columns: from 1 to {MAX_COLUMNS}"));
        }
        for (n, column) in table.columns.iter().enumerate() {
            named(&format!("{at}.columns[{n}].label"), &column.label)?;
        }
        for (n, row) in table.rows.iter().enumerate() {
            if row.len() != table.columns.len() {
                return Err(format!("{at}.rows[{n}]: a cell for each column"));
            }
            self.line(&format!("{at}.rows[{n}]"), row, depth + 1)?;
        }
        long(&format!("{at}.empty"), text(table.empty.as_ref()))?;
        pages(at, table.pages.as_ref())
    }

    /// Checks a form.
    fn form(&mut self, at: &str, form: &Form) -> Checked {
        named(&format!("{at}.submit"), &form.submit)?;
        press(&format!("{at}.press"), &form.press)?;
        let mut names = BTreeSet::new();
        for (n, field) in form.fields.iter().enumerate() {
            let at = format!("{at}.fields[{n}]");
            self.count(&at)?;
            if !is_name(&field.name) || !names.insert(&field.name) {
                return Err(format!(
                    "{at}.name: from 1 to 64 letters, digits, _, - or ., and once in a form"
                ));
            }
            named(&format!("{at}.label"), &field.label)?;
            long(&format!("{at}.hint"), text(field.hint.as_ref()))?;
            input(&format!("{at}.input"), &field.input)?;
        }
        Ok(())
    }
}

/// A text that may be missing.
fn text(text: Option<&String>) -> &str {
    text.map_or("", String::as_str)
}

/// Checks how far something is.
fn measure(at: &str, progress: &Progress) -> Checked {
    named(&format!("{at}.label"), &progress.label)?;
    figure(&format!("{at}.value"), progress.value)?;
    figure(&format!("{at}.of"), progress.of)?;
    if progress.of <= 0.0 || !(0.0..=progress.of).contains(&progress.value) {
        return Err(format!(
            "{at}.value: from 0 to what there is, which is more than 0"
        ));
    }
    Ok(())
}

/// Checks what a field takes.
fn input(at: &str, input: &Input) -> Checked {
    match input {
        Input::Line { value, max } | Input::Lines { value, max } => {
            if !(1..=100_000).contains(max) {
                return Err(format!("{at}.max: from 1 to 100000"));
            }
            if value.chars().count() > *max as usize {
                return Err(format!("{at}.value: longer than its longest"));
            }
            Ok(())
        }
        Input::Number { value, min, max, .. } => {
            for (part, number) in [("value", value), ("min", min), ("max", max)] {
                figure(&format!("{at}.{part}"), number.unwrap_or_default())?;
            }
            Ok(())
        }
        Input::Day { value } | Input::Moment { value } => value
            .as_deref()
            .map_or(Ok(()), |v| short(&format!("{at}.value"), v)),
        Input::Switch { .. } => Ok(()),
        Input::One { options, value } => {
            choices(at, options)?;
            if value.is_empty() || options.iter().any(|o| o.value == *value) {
                Ok(())
            } else {
                Err(format!("{at}.value: none of the options"))
            }
        }
        Input::Several { options, values } => {
            choices(at, options)?;
            if values.iter().all(|v| options.iter().any(|o| o.value == *v)) {
                Ok(())
            } else {
                Err(format!("{at}.values: one that is none of the options"))
            }
        }
    }
}

/// Checks the options of a field: each with a value of its own.
fn choices(at: &str, options: &[Choice]) -> Checked {
    if options.len() > MAX_OPTIONS {
        return Err(format!("{at}.options: more than {MAX_OPTIONS}"));
    }
    let mut values = BTreeSet::new();
    for (n, option) in options.iter().enumerate() {
        named(&format!("{at}.options[{n}].text"), &option.text)?;
        if option.value.is_empty() || option.value.len() > 1000 || !values.insert(&option.value) {
            return Err(format!("{at}.options[{n}].value: one of its own, and not empty"));
        }
    }
    Ok(())
}

/// Checks how other pages are reached.
fn pages(at: &str, pages: Option<&Pages>) -> Checked {
    let Some(pages) = pages else {
        return Ok(());
    };
    if let Some(text) = &pages.text {
        named(&format!("{at}.pages.text"), text)?;
    }
    for (part, to) in [("previous", &pages.previous), ("next", &pages.next)] {
        if let Some(to) = to {
            press(&format!("{at}.pages.{part}"), to)?;
        }
    }
    Ok(())
}

/// Checks an action with what it receives.
fn press(at: &str, press: &Press) -> Checked {
    if !is_name(&press.action) {
        return Err(format!("{at}.action: from 1 to 64 letters, digits, _, - or ."));
    }
    let size = match &press.input {
        Value::Null => 0,
        input => input.to_string().len(),
    };
    if size > MAX_INPUT {
        return Err(format!("{at}.input: {size} bytes, and {MAX_INPUT} at most"));
    }
    Ok(())
}

/// Checks a text that names something: there is one, and it is short.
fn named(at: &str, text: &str) -> Checked {
    if text.trim().is_empty() {
        return Err(format!("{at}: empty"));
    }
    if text.chars().count() > MAX_NAME {
        return Err(format!("{at}: longer than {MAX_NAME} characters"));
    }
    Ok(())
}

/// Checks a text of any kind.
fn long(at: &str, text: &str) -> Checked {
    if text.chars().count() > MAX_TEXT {
        return Err(format!("{at}: longer than {MAX_TEXT} characters"));
    }
    Ok(())
}

/// Checks something written in a few letters, such as an identifier or an instant.
fn short(at: &str, text: &str) -> Checked {
    if text.is_empty() || text.len() > 64 {
        return Err(format!("{at}: from 1 to 64 letters"));
    }
    Ok(())
}

/// Checks a number.
fn figure(at: &str, value: f64) -> Checked {
    if value.is_finite() {
        Ok(())
    } else {
        Err(format!("{at}: not a number"))
    }
}

/// Checks where something leads.
fn place(at: &str, address: &str) -> Checked {
    if is_place(address) {
        Ok(())
    } else {
        Err(format!(
            "{at}: neither a path of the campus nor an address that starts with https://"
        ))
    }
}
