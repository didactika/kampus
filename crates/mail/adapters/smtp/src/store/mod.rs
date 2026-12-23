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
// @package   kampus-mail-smtp
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A client of an SMTP server: each message is built as plain text in UTF-8, dated and with an id, and
//! handed to the server through a pool of connections.

use std::error::Error as _;
use std::fmt;
use std::time::Duration;

use async_trait::async_trait;
use kampus_common::{AdapterSettings, Error, FieldError, Result};
use kampus_mail::{FAILED, MISCONFIGURED, Mail, Mailer, REJECTED, UNUSABLE};
use lettre::message::header::ContentType;
use lettre::message::{Attachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

/// How long talking to the server may take.
const TIMEOUT: Duration = Duration::from_secs(30);

/// An SMTP server and the sender of its messages.
pub struct Smtp {
    /// The pool of connections to the server.
    transport: AsyncSmtpTransport<Tokio1Executor>,
    /// Who the messages come from.
    from: Mailbox,
}

impl fmt::Debug for Smtp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Smtp")
            .field("from", &self.from.to_string())
            .finish_non_exhaustive()
    }
}

/// The error of a message that may go later.
fn later(code: &'static str, cause: &str) -> Error {
    Error::unavailable(code).with_param("cause", cause.to_owned())
}

/// The class, subject and detail of the enhanced status code (RFC 3463) of a reply, when it has one: `5.1.1`.
fn enhanced(reply: &str) -> Option<(u16, u16, u16)> {
    reply.split_whitespace().find_map(|word| {
        let mut parts = word.trim_matches(|c: char| !c.is_ascii_digit()).split('.');
        let mut next = || parts.next()?.parse::<u16>().ok();
        let found = (next()?, next()?, next()?);
        (parts.next().is_none() && matches!(found.0, 2 | 4 | 5)).then_some(found)
    })
}

/// What a reply that refuses a message means for it: gone for good only when it says so of the recipient or of the
/// message itself. A refusal of the credentials, of the sender or by a policy is told as what it is, since the message
/// goes once an operator puts it right.
fn refusal(code: u16, reply: &str) -> Error {
    match code {
        421 => return later(UNUSABLE, "closed"),
        454 | 530 | 534 | 535 | 538 => return later(UNUSABLE, "authentication"),
        400..=499 => return later(FAILED, "refused_for_now"),
        _ => {}
    }
    let for_good = match enhanced(reply) {
        // The sender does not exist or is not valid; everything else about addresses and mailboxes is the recipient.
        Some((_, 1, 7 | 8)) => false,
        Some((_, 1 | 2 | 4 | 6, _) | (_, 3, 4)) => true,
        Some(_) => false,
        None => matches!(code, 550..=553 | 556),
    };
    if for_good {
        Error::validation(REJECTED, vec![FieldError::new("to", "rejected")])
    } else {
        later(MISCONFIGURED, "refused")
    }
}

/// The error of settings that cannot open the adapter.
fn invalid(field: &str, rule: &str) -> Error {
    Error::validation("mail.settings_invalid", vec![FieldError::new(field, rule)])
}

impl Smtp {
    /// Opens the server of the settings, without connecting yet.
    ///
    /// # Errors
    ///
    /// `validation` (`mail.settings_invalid`) for a URL that is not an SMTP one, without a `from` option, or
    /// with a `from` that is not an address.
    pub fn open(settings: &AdapterSettings) -> Result<Self> {
        let from: Mailbox = settings
            .option("from")
            .ok_or_else(|| invalid("from", "required"))?
            .parse()
            .map_err(|_| invalid("from", "email"))?;
        let builder = AsyncSmtpTransport::<Tokio1Executor>::from_url(&settings.url)
            .map_err(|_| invalid("url", "smtp"))?;
        let builder = match (settings.option("username"), settings.option("password")) {
            (Some(user), Some(password)) => {
                builder.credentials(Credentials::new(user.to_owned(), password.to_owned()))
            }
            (None, None) => builder,
            _ => return Err(invalid("password", "with_username")),
        };
        Ok(Self {
            transport: builder.timeout(Some(TIMEOUT)).build(),
            from,
        })
    }

    /// The message of a mail, from the sender of this server: its text alone, or its text and its page as
    /// alternatives, the page with the pictures it shows.
    fn message(&self, mail: &Mail) -> Result<Message> {
        let invalid = |_| Error::validation("mail.invalid", vec![FieldError::new("to", "email")]);
        let mut builder = Message::builder()
            .from(self.from.clone())
            .subject(mail.subject())
            .date_now();
        for to in mail.to() {
            builder = builder.to(to
                .parse()
                .map_err(|_| Error::validation("mail.invalid", vec![FieldError::new("to", "email")]))?);
        }
        let Some(page) = mail.page() else {
            return builder
                .header(ContentType::TEXT_PLAIN)
                .body(mail.text().to_owned())
                .map_err(invalid);
        };
        if mail.pictures().is_empty() {
            return builder
                .multipart(MultiPart::alternative_plain_html(
                    mail.text().to_owned(),
                    page.to_owned(),
                ))
                .map_err(invalid);
        }
        let mut related = MultiPart::related().singlepart(SinglePart::html(page.to_owned()));
        for picture in mail.pictures() {
            let kind = ContentType::parse(&picture.media_type).map_err(|_| {
                Error::validation("mail.invalid", vec![FieldError::new("pictures", "media_type")])
            })?;
            related = related
                .singlepart(Attachment::new_inline(picture.name.clone()).body(picture.content.clone(), kind));
        }
        builder
            .multipart(
                MultiPart::alternative()
                    .singlepart(SinglePart::plain(mail.text().to_owned()))
                    .multipart(related),
            )
            .map_err(invalid)
    }
}

#[async_trait]
impl Mailer for Smtp {
    async fn send(&self, mail: &Mail) -> Result<()> {
        let message = self.message(mail)?;
        let Err(error) = self.transport.send(message).await else {
            return Ok(());
        };
        if let Some(code) = error.status() {
            let reply = error.source().map_or_default(ToString::to_string);
            return Err(refusal(code.into(), &reply));
        }
        // Without an answer to read, a server that still takes connections failed with this message alone.
        self.check().await?;
        let cause = if error.is_timeout() {
            "timeout"
        } else {
            "connection"
        };
        Err(later(FAILED, cause))
    }

    async fn check(&self) -> Result<()> {
        match self.transport.test_connection().await {
            Ok(true) => Ok(()),
            Err(error) if error.status().is_some_and(|c| u16::from(c) >= 530) => {
                Err(later(UNUSABLE, "authentication"))
            }
            _ => Err(later(UNUSABLE, "connect")),
        }
    }
}
