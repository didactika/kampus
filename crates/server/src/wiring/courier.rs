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
// @package   kampus-server
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The notices of identity by mail: each written in the language of its reader, dressed with the brand of the campus
//! and sent through the mailer of the build. Identity is built before users and customisation, so the courier is
//! bound to them once they exist.

use std::sync::{Arc, OnceLock};

use async_trait::async_trait;
use kampus_common::{Error, Result};
use kampus_identity::support::letters::letter;
use kampus_identity::{Courier, Message};
use kampus_mail::{Action, Letterhead, Mail, Mailer};
use kampus_users::Users;

use super::letterhead::CampusLetterhead;

/// Sends the notices of identity by mail.
#[derive(Clone)]
pub struct MailCourier {
    /// What sends the messages.
    mailer: Arc<dyn Mailer>,
    /// Who knows the language of a person, and the letterhead, once they are built.
    bound: Arc<OnceLock<(Users, Arc<CampusLetterhead>)>>,
}

impl std::fmt::Debug for MailCourier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MailCourier")
            .field("bound", &self.bound.get().is_some())
            .finish_non_exhaustive()
    }
}

impl MailCourier {
    /// The courier over a mailer, not yet bound.
    #[must_use]
    pub fn new(mailer: Arc<dyn Mailer>) -> Self {
        Self {
            mailer,
            bound: Arc::new(OnceLock::new()),
        }
    }

    /// Binds the courier, and every copy of it; a second binding is ignored.
    pub fn bind(&self, users: Users, letterhead: Arc<CampusLetterhead>) {
        let _ = self.bound.set((users, letterhead));
    }
}

#[async_trait]
impl Courier for MailCourier {
    async fn send(&self, message: Message) -> Result<()> {
        let (users, letterhead) = self
            .bound
            .get()
            .ok_or_else(|| Error::unavailable("server.courier_not_bound"))?;
        let language = match users.language_of(message.account).await? {
            Some(language) => language,
            None => letterhead.language(Some(message.campus.as_uuid())).await,
        };
        let written = letter(&message.notice, &language, letterhead.client());
        let mail = Mail::new(vec![message.email], &written.subject, &written.text)?;
        let action = written.action.map(|(label, url)| Action { label, url });
        let dressed = letterhead
            .dress(Some(message.campus.as_uuid()), &language, mail, action)
            .await;
        self.mailer.send(&dressed).await
    }
}
