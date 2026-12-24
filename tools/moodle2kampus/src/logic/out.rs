//! The statements of a function in Rust before they are written: what nobody uses is taken out, the changes that go
//! together are put in a transaction, and only then they become text.

use super::value::{Code, Ty};

/// Where the connection of a read goes in the code.
pub(super) const READS: char = '\u{1}';

/// Where the connection of a change goes.
pub(super) const WRITES: char = '\u{2}';

/// Where the connection of an event that is published goes, before the event.
pub(super) const PUBLISHES: char = '\u{3}';

/// What is left before a call that asks for a connection of its own, which nothing with a transaction open may do.
pub(super) const ASKS: char = '\u{4}';

/// A statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Out {
    /// Gives a name to a value.
    Let {
        /// The name.
        name: String,
        /// Its variable.
        variable: usize,
        /// The value.
        code: String,
    },
    /// Does something.
    Do(String),
    /// Runs one of several blocks.
    If {
        /// Each condition with its block.
        branches: Vec<(String, Vec<Out>)>,
        /// What runs when none holds.
        otherwise: Option<Vec<Out>>,
    },
    /// Gives a name to a value one of several blocks works out.
    LetIf {
        /// The name.
        name: String,
        /// Its variable.
        variable: usize,
        /// Each condition with its block and the value; without a value, the block leaves the function.
        branches: Vec<(String, Vec<Out>, Option<String>)>,
        /// The same when none holds.
        otherwise: (Vec<Out>, Option<String>),
    },
    /// Gives a name to a value that may not be there, or leaves.
    Guard {
        /// The name.
        name: String,
        /// The value.
        code: String,
        /// What leaves the function.
        otherwise: Vec<Out>,
    },
    /// Goes through a list.
    For {
        /// The name of each element, with what takes it apart.
        pattern: String,
        /// Its variable.
        variable: usize,
        /// The list.
        over: String,
        /// The block.
        body: Vec<Out>,
    },
    /// Leaves the function with a value.
    Return(Option<Code>),
    /// Leaves the function with an error.
    Fail(String),
    /// Leaves a loop.
    Break,
    /// Goes to the next turn of a loop.
    Continue,
    /// Opens a transaction.
    Begin,
    /// Keeps what a transaction changed.
    Commit,
}

impl Out {
    /// Calls `visit` with every piece of code of it and of what is inside, and says whether it repeats.
    fn each<'o>(&'o self, inside: bool, visit: &mut dyn FnMut(&'o str, bool)) {
        let all = |list: &'o [Self], visit: &mut dyn FnMut(&'o str, bool)| {
            for out in list {
                out.each(inside, visit);
            }
        };
        match self {
            Self::Let { code, .. } | Self::Do(code) | Self::Fail(code) => visit(code, inside),
            Self::If { branches, otherwise } => {
                for (condition, block) in branches {
                    visit(condition, inside);
                    all(block, visit);
                }
                all(otherwise.as_deref().unwrap_or_default(), visit);
            }
            Self::LetIf {
                branches, otherwise, ..
            } => {
                for (condition, block, value) in branches {
                    visit(condition, inside);
                    all(block, visit);
                    visit(value.as_deref().unwrap_or(""), inside);
                }
                all(&otherwise.0, visit);
                visit(otherwise.1.as_deref().unwrap_or(""), inside);
            }
            Self::Guard { code, otherwise, .. } => {
                visit(code, inside);
                all(otherwise, visit);
            }
            Self::For { over, body, .. } => {
                visit(over, inside);
                for out in body {
                    out.each(true, visit);
                }
            }
            Self::Return(Some(value)) => visit(&value.text, inside),
            Self::Return(None) | Self::Break | Self::Continue | Self::Begin | Self::Commit => {}
        }
    }

    /// Whether it leaves the function or the turn of a loop, whatever happens.
    pub(super) fn leaves(&self) -> bool {
        match self {
            Self::Return(_) | Self::Fail(_) | Self::Break | Self::Continue => true,
            Self::If {
                branches,
                otherwise: Some(otherwise),
            } => branches.iter().all(|(_, b)| ends(b)) && ends(otherwise),
            _ => false,
        }
    }

    /// Whether a mark is anywhere in it.
    pub(super) fn has(&self, mark: char) -> bool {
        let mut found = false;
        self.each(false, &mut |code, _| found |= code.contains(mark));
        found
    }
}

/// Whether a block always leaves.
pub(super) fn ends(block: &[Out]) -> bool {
    block.last().is_some_and(Out::leaves)
}

/// The names in some code, those written inside its texts between braces included.
fn names(code: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let bytes = code.as_bytes();
    let (mut at, mut start) = (0, None);
    let (mut quoted, mut inside) = (false, false);
    while at <= bytes.len() {
        let byte = bytes.get(at).copied().unwrap_or(b' ');
        let is_name = byte.is_ascii_alphanumeric() || byte == b'_';
        if is_name && (!quoted || inside) {
            start.get_or_insert(at);
        } else if let Some(from) = start.take() {
            found.push(&code[from..at]);
        }
        match byte {
            b'\\' if quoted => at += 1,
            b'"' => (quoted, inside) = (!quoted, false),
            b'{' if quoted => inside = true,
            b'}' | b' ' if quoted => inside = false,
            _ => {}
        }
        at += 1;
    }
    found
}

/// Whether some code uses a name.
pub(super) fn uses(code: &str, name: &str) -> bool {
    names(code).contains(&name)
}

/// Whether some code may fail or wait, so it is kept even when nobody uses its value.
fn acts(code: &str) -> bool {
    code.contains('?') || code.contains(".await") || code.contains([READS, WRITES, PUBLISHES, ASKS])
}

/// Takes out the names nobody uses; what may fail is still done.
pub(super) fn tidy(block: &mut Vec<Out>) {
    loop {
        let unused = |block: &[Out], name: &str| {
            let mut found = false;
            for out in block {
                out.each(false, &mut |code, _| found |= uses(code, name));
            }
            !found
        };
        let whole = block.clone();
        let mut changed = false;
        sweep(block, &|name| unused(&whole, name), &mut changed);
        if !changed {
            return;
        }
    }
}

/// Takes the names nobody uses out of a block and of those inside.
fn sweep(block: &mut Vec<Out>, unused: &dyn Fn(&str) -> bool, changed: &mut bool) {
    let mut kept = Vec::with_capacity(block.len());
    for mut out in std::mem::take(block) {
        match &mut out {
            Out::Let { name, code, .. } if unused(name) => {
                *changed = true;
                if acts(code) {
                    kept.push(Out::Do(std::mem::take(code)));
                }
                continue;
            }
            Out::If { branches, otherwise } => {
                for (_, inside) in branches.iter_mut() {
                    sweep(inside, unused, changed);
                }
                if let Some(inside) = otherwise {
                    sweep(inside, unused, changed);
                }
                if otherwise.as_ref().is_some_and(Vec::is_empty) {
                    *otherwise = None;
                }
            }
            Out::LetIf {
                branches, otherwise, ..
            } => {
                for (_, inside, _) in branches.iter_mut() {
                    sweep(inside, unused, changed);
                }
                sweep(&mut otherwise.0, unused, changed);
            }
            Out::Guard { otherwise, .. } => sweep(otherwise, unused, changed),
            Out::For { body, .. } => sweep(body, unused, changed),
            _ => {}
        }
        kept.push(out);
    }
    *block = kept;
}

/// Puts the changes that go together in a transaction: two of them or more, those of a loop, and a change with the event
/// that tells it. It is only done when nothing between them asks for another connection.
pub(super) fn together(block: &mut Vec<Out>) {
    let touches = |out: &Out| out.has(WRITES) || out.has(PUBLISHES);
    let (Some(first), Some(last)) = (block.iter().position(touches), block.iter().rposition(touches)) else {
        return;
    };
    let range = &block[first..=last];
    let (mut writes, mut publishes) = (0, 0);
    for out in range {
        out.each(false, &mut |code, repeats| {
            writes += code.matches(WRITES).count() * if repeats { 2 } else { 1 };
            publishes += code.matches(PUBLISHES).count();
        });
    }
    if range.iter().any(|o| o.has(ASKS)) || writes == 0 || writes + publishes < 2 {
        return;
    }
    let mut inside: Vec<Out> = block.drain(first..=last).collect();
    connect(&mut inside);
    inside.insert(0, Out::Begin);
    if !ends(&inside) {
        inside.push(Out::Commit);
    }
    let after = block.split_off(first);
    block.extend(inside);
    block.extend(after);
}

/// Gives the transaction to the code of a block, and keeps it before leaving.
fn connect(block: &mut Vec<Out>) {
    let give = |code: &mut String| {
        *code = code
            .replace([READS, WRITES], "&mut *tx")
            .replace(PUBLISHES, "&mut tx, ");
    };
    let mut done = Vec::with_capacity(block.len());
    for mut out in std::mem::take(block) {
        match &mut out {
            Out::Let { code, .. } | Out::Do(code) | Out::Fail(code) => give(code),
            Out::If { branches, otherwise } => {
                for (condition, inside) in branches {
                    give(condition);
                    connect(inside);
                }
                if let Some(inside) = otherwise {
                    connect(inside);
                }
            }
            Out::LetIf {
                branches, otherwise, ..
            } => {
                for (condition, inside, value) in branches {
                    give(condition);
                    connect(inside);
                    if let Some(value) = value {
                        give(value);
                    }
                }
                connect(&mut otherwise.0);
                if let Some(value) = &mut otherwise.1 {
                    give(value);
                }
            }
            Out::Guard { code, otherwise, .. } => {
                give(code);
                connect(otherwise);
            }
            Out::For { over, body, .. } => {
                give(over);
                connect(body);
            }
            Out::Return(value) => {
                if let Some(value) = value.as_mut().filter(|v| acts(&v.text)) {
                    give(&mut value.text);
                    done.push(Out::Do(format!("let kept = {}", value.text)));
                    value.text = "kept".to_owned();
                    value.whole = true;
                }
                done.push(Out::Commit);
            }
            Out::Break | Out::Continue | Out::Begin | Out::Commit => {}
        }
        done.push(out);
    }
    *block = done;
}

/// What a function knows when it is written.
pub(super) struct Writing<'w> {
    /// Whether each variable changes.
    pub(super) changes: &'w [bool],
    /// What it answers.
    pub(super) answers: &'w Ty,
    /// Whether it may fail.
    pub(super) fails: bool,
}

impl Writing<'_> {
    /// A value the function answers, as it is left with.
    fn answer(&self, value: Option<&Code>) -> String {
        let text = value.map_or("()", |v| v.text.as_str());
        if !self.fails {
            return if *self.answers == Ty::Nothing {
                String::new()
            } else {
                text.to_owned()
            };
        }
        let single = value.is_some_and(|v| v.whole) && !text.contains("if ");
        match text.strip_suffix('?').filter(|_| single) {
            Some(result) => result.to_owned(),
            None => format!("Ok({text})"),
        }
    }

    /// The name of a variable, with what says that it changes.
    fn named(&self, name: &str, variable: usize) -> String {
        if self.changes.get(variable).copied().unwrap_or_default() {
            format!("mut {name}")
        } else {
            name.to_owned()
        }
    }

    /// A block; the last statement of the function is its value.
    pub(super) fn block(&self, block: &[Out], last: bool) -> String {
        let mut text = String::new();
        for (position, out) in block.iter().enumerate() {
            text.push_str(&self.statement(out, last && position + 1 == block.len()));
        }
        text
    }

    /// The blocks of a choice.
    fn choice(&self, branches: &[(String, Vec<Out>)], otherwise: Option<&[Out]>, last: bool) -> String {
        let mut text = String::new();
        for (position, (condition, block)) in branches.iter().enumerate() {
            text.push_str(if position == 0 { "if " } else { " else if " });
            text.push_str(&format!("{condition} {{\n{}}}", self.block(block, last)));
        }
        if let Some(block) = otherwise {
            text.push_str(&format!(" else {{\n{}}}", self.block(block, last)));
        }
        text + "\n"
    }

    /// A statement.
    fn statement(&self, out: &Out, last: bool) -> String {
        match out {
            Out::Let {
                name,
                variable,
                code,
            } => format!("let {} = {code};\n", self.named(name, *variable)),
            Out::Do(code) => format!("{code};\n"),
            Out::If { branches, otherwise } => {
                self.choice(branches, otherwise.as_deref(), last && out.leaves())
            }
            Out::LetIf {
                name,
                variable,
                branches,
                otherwise,
            } => {
                let block = |block: &[Out], value: &Option<String>| {
                    format!(
                        "{{\n{}{}\n}}",
                        self.block(block, false),
                        value.as_deref().unwrap_or("")
                    )
                };
                let chosen: Vec<String> = branches
                    .iter()
                    .map(|(condition, inside, value)| format!("if {condition} {}", block(inside, value)))
                    .collect();
                format!(
                    "let {} = {} else {};\n",
                    self.named(name, *variable),
                    chosen.join(" else "),
                    block(&otherwise.0, &otherwise.1)
                )
            }
            Out::Guard {
                name,
                code,
                otherwise,
            } => format!(
                "let Some({name}) = {code} else {{\n{}}};\n",
                self.block(otherwise, false)
            ),
            Out::For {
                pattern,
                variable,
                over,
                body,
            } => format!(
                "for {} in {over} {{\n{}}}\n",
                self.named(pattern, *variable),
                self.block(body, false)
            ),
            Out::Return(value) if last => self.answer(value.as_ref()) + "\n",
            Out::Return(value) => format!("return {};\n", self.answer(value.as_ref())),
            Out::Fail(error) if last => format!("Err({error})\n"),
            Out::Fail(error) => format!("return Err({error});\n"),
            Out::Break => "break;\n".to_owned(),
            Out::Continue => "continue;\n".to_owned(),
            Out::Begin => "let mut tx = self.db.begin().await?;\n".to_owned(),
            Out::Commit => "tx.commit().await.map_err(kampus_db::classify)?;\n".to_owned(),
        }
    }
}

/// The code of a function without the marks a transaction would have taken.
pub(super) fn plain(text: &str) -> String {
    text.replace([READS, WRITES], "self.db.pool()")
        .replace(&format!("self.publish_in({PUBLISHES}"), "self.publish(")
        .replace(ASKS, "")
}
