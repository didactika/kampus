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
// @package   kampus-identity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The notices of identity on their way to their owner: left in the queue sealed, since they carry the secret of a
//! link or a code, and delivered by a job.

use base64::Engine;
use base64::engine::general_purpose::STANDARD_NO_PAD;
use kampus_common::{Error, ErrorKind, Result};
use kampus_tasks::Tasks;
use serde_json::{Value, json};

use crate::jobs::DELIVER_NOTICE;
use crate::{Identity, Message};

impl Identity {
    /// Leaves a notice in the queue, sealed.
    pub(crate) async fn enqueue_notice(&self, tasks: &Tasks, message: &Message) -> Result<()> {
        let plain = serde_json::to_vec(message).map_err(|_| Error::internal("identity.notice_unwritable"))?;
        let sealed = STANDARD_NO_PAD.encode(self.key.seal(&plain)?);
        tasks
            .enqueue(DELIVER_NOTICE, &json!({ "sealed": sealed }), None)
            .await?;
        Ok(())
    }

    /// Delivers a notice left in the queue. One the mail server refuses for good is given up, with a warning.
    ///
    /// # Errors
    ///
    /// `internal` for a payload this installation did not seal, and what the courier answers when the notice
    /// cannot be delivered now, so that it is tried again.
    pub async fn deliver_queued(&self, payload: &Value) -> Result<()> {
        let unreadable = || Error::internal("identity.notice_unreadable");
        let sealed = payload["sealed"].as_str().ok_or_else(unreadable)?;
        let sealed = STANDARD_NO_PAD.decode(sealed).map_err(|_| unreadable())?;
        let message: Message = serde_json::from_slice(&self.key.open(&sealed)?).map_err(|_| unreadable())?;
        let (account, notice) = (message.account, message.notice.name());
        match self.courier.send(message).await {
            Err(error) if error.kind() == ErrorKind::Validation => {
                tracing::warn!(%account, notice, code = error.code(), "identity notice refused for good");
                Ok(())
            }
            other => other,
        }
    }
}
