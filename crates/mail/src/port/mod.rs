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
// @package   kampus-mail
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The mail port: one plain text message, checked before it leaves, and what sends it.

use std::fmt;

use async_trait::async_trait;
use base64::Engine;
use kampus_common::{Error, FieldError, Result};

/// The code of a message the server refuses for good: a recipient it does not know, or a message it never takes.
pub const REJECTED: &str = "mail.rejected";

/// The code of a message that could not be sent this time.
pub const FAILED: &str = "mail.failed";

/// The code of a message refused for what sends it rather than for whom it is for: the sender the installation uses is
/// not allowed, or a policy of the server. It goes once an operator puts it right.
pub const MISCONFIGURED: &str = "mail.misconfigured";

/// The code of a server nothing can be sent through now: it cannot be reached, or it refuses the credentials of the
/// installation.
pub const UNUSABLE: &str = "mail.unusable";

/// The longest subject kept; a longer one is cut.
pub const MAX_SUBJECT: usize = 200;

/// The most recipients of one message.
pub const MAX_RECIPIENTS: usize = 50;

/// A picture a message shows in its text, sent inside the message itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// The name the text refers to it by (`cid:` and this name).
    pub name: String,
    /// Its media type, such as `image/png`.
    pub media_type: String,
    /// Its content.
    pub content: Vec<u8>,
}

/// A message to one or more addresses: its text, and the same dressed as a page for the programs that show one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mail {
    /// Where it goes.
    to: Vec<String>,
    /// Its subject, on one line.
    subject: String,
    /// Its text.
    text: String,
    /// The same as a page, when it has one.
    html: Option<String>,
    /// The pictures its page shows.
    pictures: Vec<Picture>,
}

/// Whether an address can be written in a header as it is: one `@` between a local part and a domain, and
/// nothing that ends a header or opens another address.
fn plain_address(address: &str) -> bool {
    let Some((local, domain)) = address.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && address.len() <= 254
        && !domain.contains('@')
        && address
            .chars()
            .all(|c| c.is_ascii_graphic() && !matches!(c, '<' | '>' | ',' | ';' | '"' | '(' | ')' | '\\'))
}

impl Mail {
    /// A message, with a subject folded onto one line and cut to [`MAX_SUBJECT`] characters.
    ///
    /// # Errors
    ///
    /// `validation` (`mail.invalid`) without recipients, with more than [`MAX_RECIPIENTS`], or with an
    /// address that is not a plain one.
    pub fn new(to: Vec<String>, subject: &str, text: &str) -> Result<Self> {
        if to.is_empty() || to.len() > MAX_RECIPIENTS {
            return Err(Error::validation(
                "mail.invalid",
                vec![FieldError::new("to", "count")],
            ));
        }
        if !to.iter().all(|a| plain_address(a)) {
            return Err(Error::validation(
                "mail.invalid",
                vec![FieldError::new("to", "email")],
            ));
        }
        let subject: String = subject
            .split(|c: char| c.is_control())
            .filter(|part| !part.trim().is_empty())
            .map(str::trim)
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(MAX_SUBJECT)
            .collect();
        Ok(Self {
            to,
            subject,
            text: text.replace("\r\n", "\n"),
            html: None,
            pictures: Vec::new(),
        })
    }

    /// The same message with its text dressed as a page, and the pictures that page shows.
    #[must_use]
    pub fn with_page(self, html: String, pictures: Vec<Picture>) -> Self {
        Self {
            html: Some(html),
            pictures,
            ..self
        }
    }

    /// Where it goes.
    #[must_use]
    pub fn to(&self) -> &[String] {
        &self.to
    }

    /// Its subject, on one line.
    #[must_use]
    pub fn subject(&self) -> &str {
        &self.subject
    }

    /// Its text, with `\n` line ends.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The same as a page, when it has one.
    #[must_use]
    pub fn page(&self) -> Option<&str> {
        self.html.as_deref()
    }

    /// Its page with the pictures written into it, to show it where nothing is attached; nothing without a page.
    #[must_use]
    pub fn standalone(&self) -> String {
        let mut html = self.html.clone().unwrap_or_default();
        for picture in &self.pictures {
            let data = base64::engine::general_purpose::STANDARD.encode(&picture.content);
            html = html.replace(
                &format!("cid:{}", picture.name),
                &format!("data:{};base64,{data}", picture.media_type),
            );
        }
        html
    }

    /// The pictures its page shows.
    #[must_use]
    pub fn pictures(&self) -> &[Picture] {
        &self.pictures
    }
}

/// What a message is told with besides its subject and its text: a button that leads somewhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    /// What the button says.
    pub label: String,
    /// Where it leads.
    pub url: String,
}

/// Dresses the messages of a campus with its brand: its name, its colour, its logo and its foot.
#[async_trait]
pub trait Letterhead: Send + Sync + fmt::Debug {
    /// The language a campus, or the installation without one, speaks to whoever chose none.
    async fn language(&self, campus: Option<uuid::Uuid>) -> String;

    /// The message with its page in a language, for the campus given or for the installation without one; without an
    /// action its button opens the campus. A mail is never lost to its looks: a brand that cannot be read is
    /// replaced by that of the product.
    async fn dress(
        &self,
        campus: Option<uuid::Uuid>,
        language: &str,
        mail: Mail,
        action: Option<Action>,
    ) -> Mail;
}

/// The mail port.
#[async_trait]
pub trait Mailer: Send + Sync + fmt::Debug {
    /// Sends one message.
    ///
    /// # Errors
    ///
    /// `validation` ([`REJECTED`]) when the server refuses the recipient or the message for good, so it is not tried
    /// again, and `unavailable` when it may go later: [`FAILED`] for a failure of this message, [`MISCONFIGURED`] when
    /// it is refused for what sends it, and [`UNUSABLE`] when nothing goes through the server now.
    async fn send(&self, mail: &Mail) -> Result<()>;

    /// Checks that the server answers, for the readiness of the process.
    ///
    /// # Errors
    ///
    /// `unavailable` when it does not.
    async fn check(&self) -> Result<()>;
}
