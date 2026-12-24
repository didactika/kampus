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

//! What a view is made of. Each element says what something is, never how it looks: the campus gives it its look, its
//! place on a narrow screen and what a screen reader says of it.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::form::Form;

/// An element of a view. Those that fit on a line ([`Element::is_inline`]) also go in the cells of a table, in the
/// facts, at the end of an item and in a row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewElement"))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Element {
    /// The title of what follows.
    Heading(Heading),
    /// A text.
    Text(Text),
    /// A number, written as the person writes numbers.
    Number(Number),
    /// An instant, told in the time zone of the person.
    Moment(Moment),
    /// A day.
    Day(Day),
    /// A state, or a count, that stands out.
    Badge(Badge),
    /// How far something is.
    Progress(Progress),
    /// A link.
    Link(Link),
    /// Something to press.
    Button(Button),
    /// Several of these on one line.
    Row(Row),
    /// An image of the files of the plugin.
    Image(Image),
    /// Something the person has to notice.
    Notice(Notice),
    /// Things, one under another.
    List(List),
    /// Names with their value.
    Facts(Facts),
    /// Rows and columns.
    Table(Table),
    /// What a person fills in.
    Form(Form),
    /// Elements that belong together, on a card of their own.
    Section(Section),
    /// Elements side by side, one under another where they do not fit.
    Columns(Columns),
}

/// Makes the elements that are written `Element::X(X)` from their part.
macro_rules! from {
    ($($part:ident),+ $(,)?) => {
        $(impl From<$part> for Element {
            fn from(part: $part) -> Self {
                Self::$part(part)
            }
        })+
    };
}

from!(
    Heading, Text, Number, Moment, Day, Badge, Progress, Link, Button, Row, Image, Notice, List, Facts,
    Table, Form, Section, Columns
);

impl From<&str> for Element {
    fn from(text: &str) -> Self {
        Text::new(text).into()
    }
}

impl From<String> for Element {
    fn from(text: String) -> Self {
        Text::new(text).into()
    }
}

impl Element {
    /// Whether it fits on a line.
    #[must_use]
    pub const fn is_inline(&self) -> bool {
        matches!(
            self,
            Self::Text(_)
                | Self::Number(_)
                | Self::Moment(_)
                | Self::Day(_)
                | Self::Badge(_)
                | Self::Progress(_)
                | Self::Link(_)
                | Self::Button(_)
                | Self::Row(_)
        )
    }
}

/// What something means, which gives it its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewTone"))]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    /// Nothing in particular.
    #[default]
    Neutral,
    /// Something to know.
    Info,
    /// It is well.
    Success,
    /// It needs attention.
    Warning,
    /// It is wrong, or it removes something.
    Danger,
}

/// How much of a title a heading is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewLevel"))]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// Of a part of the view.
    #[default]
    Part,
    /// Of something inside a part.
    Detail,
}

/// The title of what follows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewHeading"))]
#[serde(deny_unknown_fields)]
pub struct Heading {
    /// Its text.
    pub text: String,
    /// How much of a title it is.
    #[serde(default)]
    pub level: Level,
}

impl Heading {
    /// The title of a part of the view.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            level: Level::Part,
        }
    }

    /// The title of something inside a part.
    #[must_use]
    pub fn detail(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            level: Level::Detail,
        }
    }
}

/// How a text is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewStyle"))]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// As any text.
    #[default]
    Normal,
    /// It matters more than what is around it.
    Strong,
    /// It matters less.
    Quiet,
    /// The figure, or the few words, the view is about.
    Large,
}

/// A text. Its line breaks are kept; anything else in it is shown as it is written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewText"))]
#[serde(deny_unknown_fields)]
pub struct Text {
    /// What it says.
    pub text: String,
    /// How it is written.
    #[serde(default)]
    pub style: Style,
}

impl Text {
    /// A text.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: Style::Normal,
        }
    }

    /// The same, written another way.
    #[must_use]
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
}

/// A number, written as the person writes numbers.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewNumber"))]
#[serde(deny_unknown_fields)]
pub struct Number {
    /// The number.
    pub value: f64,
}

impl Number {
    /// A number.
    #[must_use]
    pub const fn new(value: f64) -> Self {
        Self { value }
    }
}

/// How an instant is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewTelling"))]
#[serde(rename_all = "snake_case")]
pub enum Telling {
    /// Its day and its time.
    #[default]
    Exact,
    /// How long ago it was.
    Relative,
}

/// An instant, told in the time zone of the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewMoment"))]
#[serde(deny_unknown_fields)]
pub struct Moment {
    /// The instant, in RFC 3339.
    pub at: String,
    /// How it is told.
    #[serde(default)]
    pub told: Telling,
}

impl Moment {
    /// The day and the time of an instant.
    #[must_use]
    pub fn new(at: impl Into<String>) -> Self {
        Self {
            at: at.into(),
            told: Telling::Exact,
        }
    }

    /// How long ago an instant was.
    #[must_use]
    pub fn ago(at: impl Into<String>) -> Self {
        Self {
            at: at.into(),
            told: Telling::Relative,
        }
    }
}

/// A day, the same wherever it is read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewDay"))]
#[serde(deny_unknown_fields)]
pub struct Day {
    /// The day, such as `2027-01-31`.
    pub on: String,
}

impl Day {
    /// A day.
    #[must_use]
    pub fn new(on: impl Into<String>) -> Self {
        Self { on: on.into() }
    }
}

/// A state, or a count, that stands out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewBadge"))]
#[serde(deny_unknown_fields)]
pub struct Badge {
    /// Its text, a word or two.
    pub text: String,
    /// What it means.
    #[serde(default)]
    pub tone: Tone,
}

impl Badge {
    /// A badge.
    #[must_use]
    pub fn new(text: impl Into<String>, tone: Tone) -> Self {
        Self {
            text: text.into(),
            tone,
        }
    }
}

/// How far something is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewProgress"))]
#[serde(deny_unknown_fields)]
pub struct Progress {
    /// What it measures, which is read out with it.
    pub label: String,
    /// How much is done.
    pub value: f64,
    /// How much there is.
    pub of: f64,
}

impl Progress {
    /// How much is done of what there is.
    #[must_use]
    pub fn new(label: impl Into<String>, value: f64, of: f64) -> Self {
        Self {
            label: label.into(),
            value,
            of,
        }
    }
}

/// A link to a page of the campus, or to another site, which opens apart and says so.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewLink"))]
#[serde(deny_unknown_fields)]
pub struct Link {
    /// Its text.
    pub text: String,
    /// Where it leads: a path of the campus, such as `/courses`, or an address that starts with `https://`.
    pub to: String,
}

impl Link {
    /// A link.
    #[must_use]
    pub fn new(text: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            to: to.into(),
        }
    }
}

/// What is asked before something that cannot be undone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewConfirm"))]
#[serde(deny_unknown_fields)]
pub struct Confirm {
    /// The question.
    pub title: String,
    /// What is lost and what stays.
    pub text: String,
}

/// How much a button calls for attention.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewWeight"))]
#[serde(rename_all = "snake_case")]
pub enum Weight {
    /// What the view is for; one at most.
    Main,
    /// Any other action.
    #[default]
    Normal,
    /// The least of them.
    Quiet,
    /// It removes or stops something.
    Danger,
}

/// An action of the plugin, with what it receives.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewPress"))]
#[serde(deny_unknown_fields)]
pub struct Press {
    /// The action, by a name the plugin gives it.
    pub action: String,
    /// What it receives, as it comes back from the browser: nobody but the plugin says whether it is right.
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub input: Value,
}

impl Press {
    /// An action that receives nothing.
    #[must_use]
    pub fn new(action: impl Into<String>) -> Self {
        Self {
            action: action.into(),
            input: Value::Null,
        }
    }

    /// The same with what it receives.
    #[must_use]
    pub fn input(mut self, input: impl Into<Value>) -> Self {
        self.input = input.into();
        self
    }
}

/// Something to press.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewButton"))]
#[serde(deny_unknown_fields)]
pub struct Button {
    /// Its text, a verb.
    pub text: String,
    /// What it does.
    pub press: Press,
    /// How much it calls for attention.
    #[serde(default)]
    pub weight: Weight,
    /// What is asked before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirm: Option<Confirm>,
    /// Whether it cannot be pressed now.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub disabled: bool,
}

impl Button {
    /// A button that calls an action.
    #[must_use]
    pub fn new(text: impl Into<String>, action: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            press: Press::new(action),
            weight: Weight::Normal,
            confirm: None,
            disabled: false,
        }
    }

    /// The same with what its action receives.
    #[must_use]
    pub fn input(mut self, input: impl Into<Value>) -> Self {
        self.press.input = input.into();
        self
    }

    /// The same calling for more or less attention.
    #[must_use]
    pub fn weight(mut self, weight: Weight) -> Self {
        self.weight = weight;
        self
    }

    /// The same asking before.
    #[must_use]
    pub fn confirm(mut self, title: impl Into<String>, text: impl Into<String>) -> Self {
        self.confirm = Some(Confirm {
            title: title.into(),
            text: text.into(),
        });
        self
    }

    /// The same, which cannot be pressed when `disabled`.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Several elements on one line.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewRow"))]
#[serde(deny_unknown_fields)]
pub struct Row {
    /// The elements, which fit on a line.
    pub items: Vec<Element>,
}

impl Row {
    /// A row with nothing in it.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The same with an element more.
    #[must_use]
    pub fn with(mut self, item: impl Into<Element>) -> Self {
        self.items.push(item.into());
        self
    }
}

/// An image of the files of the plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewImage"))]
#[serde(deny_unknown_fields)]
pub struct Image {
    /// The file.
    pub file: String,
    /// What it shows, for who does not see it; empty when it only decorates.
    pub alt: String,
}

impl Image {
    /// An image.
    #[must_use]
    pub fn new(file: impl Into<String>, alt: impl Into<String>) -> Self {
        Self {
            file: file.into(),
            alt: alt.into(),
        }
    }
}

/// Something the person has to notice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewNotice"))]
#[serde(deny_unknown_fields)]
pub struct Notice {
    /// What it says.
    pub text: String,
    /// What it means.
    #[serde(default)]
    pub tone: Tone,
    /// Its title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl Notice {
    /// A notice.
    #[must_use]
    pub fn new(text: impl Into<String>, tone: Tone) -> Self {
        Self {
            text: text.into(),
            tone,
            title: None,
        }
    }

    /// The same with a title.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

/// One of the things of a list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewItem"))]
#[serde(deny_unknown_fields)]
pub struct Item {
    /// What it is.
    pub text: String,
    /// A line about it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    /// Where it leads, as in [`Link::to`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// What goes at its end, such as its state and what can be done with it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub end: Vec<Element>,
}

impl Item {
    /// Something, by its name.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            about: None,
            to: None,
            end: Vec::new(),
        }
    }

    /// The same with a line about it.
    #[must_use]
    pub fn about(mut self, about: impl Into<String>) -> Self {
        self.about = Some(about.into());
        self
    }

    /// The same leading somewhere.
    #[must_use]
    pub fn to(mut self, to: impl Into<String>) -> Self {
        self.to = Some(to.into());
        self
    }

    /// The same with an element more at its end.
    #[must_use]
    pub fn end(mut self, element: impl Into<Element>) -> Self {
        self.end.push(element.into());
        self
    }
}

/// Things, one under another.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewList"))]
#[serde(deny_unknown_fields)]
pub struct List {
    /// The things.
    pub items: Vec<Item>,
    /// Whether their order matters, so they are numbered.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ordered: bool,
    /// What is said when there are none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empty: Option<String>,
    /// How to reach the others, when it is a page of a longer list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<Pages>,
}

impl List {
    /// A list of some things.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = Item>) -> Self {
        Self {
            items: items.into_iter().collect(),
            ..Self::default()
        }
    }

    /// The same, numbered.
    #[must_use]
    pub fn ordered(mut self) -> Self {
        self.ordered = true;
        self
    }

    /// The same saying something when there is nothing in it.
    #[must_use]
    pub fn empty(mut self, text: impl Into<String>) -> Self {
        self.empty = Some(text.into());
        self
    }

    /// The same as a page of a longer list.
    #[must_use]
    pub fn pages(mut self, pages: Pages) -> Self {
        self.pages = Some(pages);
        self
    }
}

/// How to reach the other pages of a list or a table.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewPages"))]
#[serde(deny_unknown_fields)]
pub struct Pages {
    /// Which ones are shown, such as `11–20 of 57`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// What shows the page before; none on the first one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous: Option<Press>,
    /// What shows the page after; none on the last one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<Press>,
}

/// A name with its value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewFact"))]
#[serde(deny_unknown_fields)]
pub struct Fact {
    /// Its name.
    pub label: String,
    /// Its value, which fits on a line.
    pub value: Element,
}

/// Names with their value.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewFacts"))]
#[serde(deny_unknown_fields)]
pub struct Facts {
    /// The names, each with its value.
    pub items: Vec<Fact>,
}

impl Facts {
    /// No facts yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The same with one more.
    #[must_use]
    pub fn with(mut self, label: impl Into<String>, value: impl Into<Element>) -> Self {
        self.items.push(Fact {
            label: label.into(),
            value: value.into(),
        });
        self
    }
}

/// A column of a table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewColumn"))]
#[serde(deny_unknown_fields)]
pub struct Column {
    /// Its name.
    pub label: String,
    /// Whether it holds figures, which are lined up by their end.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub figures: bool,
}

/// Rows and columns.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewTable"))]
#[serde(deny_unknown_fields)]
pub struct Table {
    /// What it is a table of, which is read out before it.
    pub label: String,
    /// Its columns. The first one names each row.
    pub columns: Vec<Column>,
    /// Its rows, with a cell for each column that fits on a line.
    pub rows: Vec<Vec<Element>>,
    /// What is said when there are none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empty: Option<String>,
    /// How to reach the other rows, when it is a page of a longer table.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<Pages>,
}

impl Table {
    /// A table of something, with neither columns nor rows yet.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    /// The same with a column more.
    #[must_use]
    pub fn column(mut self, label: impl Into<String>) -> Self {
        self.columns.push(Column {
            label: label.into(),
            figures: false,
        });
        self
    }

    /// The same with a column of figures more.
    #[must_use]
    pub fn figures(mut self, label: impl Into<String>) -> Self {
        self.columns.push(Column {
            label: label.into(),
            figures: true,
        });
        self
    }

    /// The same with a row more.
    #[must_use]
    pub fn row(mut self, cells: impl IntoIterator<Item = Element>) -> Self {
        self.rows.push(cells.into_iter().collect());
        self
    }

    /// The same saying something when it has no rows.
    #[must_use]
    pub fn empty(mut self, text: impl Into<String>) -> Self {
        self.empty = Some(text.into());
        self
    }

    /// The same as a page of a longer table.
    #[must_use]
    pub fn pages(mut self, pages: Pages) -> Self {
        self.pages = Some(pages);
        self
    }
}

/// Elements that belong together, on a card of their own.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewSection"))]
#[serde(deny_unknown_fields)]
pub struct Section {
    /// Its title.
    pub title: String,
    /// What it is for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    /// What it holds.
    pub body: Vec<Element>,
}

impl Section {
    /// A section with a title.
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    /// The same saying what it is for.
    #[must_use]
    pub fn about(mut self, about: impl Into<String>) -> Self {
        self.about = Some(about.into());
        self
    }

    /// The same with an element more.
    #[must_use]
    pub fn with(mut self, element: impl Into<Element>) -> Self {
        self.body.push(element.into());
        self
    }
}

/// Elements side by side, one under another where they do not fit.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "ViewColumns"))]
#[serde(deny_unknown_fields)]
pub struct Columns {
    /// What each column holds: from two to four of them.
    pub columns: Vec<Vec<Element>>,
}

impl Columns {
    /// No columns yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The same with a column more.
    #[must_use]
    pub fn with(mut self, column: impl IntoIterator<Item = Element>) -> Self {
        self.columns.push(column.into_iter().collect());
        self
    }
}
