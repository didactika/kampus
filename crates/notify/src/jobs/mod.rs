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
// @package   kampus-notify
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The jobs of notify: sending the deliveries of email and push, when something is queued and every minute
//! for those to try again, telling the members of a conversation about a new message, and purging the messages nobody
//! keeps and the notifications past their time, every night.

use kampus_common::{Error, FieldError};
use kampus_module::{JobDeclaration, JobFuture, JobRun, ScheduleDeclaration};

use crate::service::announce::ANNOUNCE_JOB;
use crate::{MessageId, Notify};

/// How long one run sends deliveries before it leaves the rest to the next minute's: well below the time it may take.
const DELIVER_FOR: std::time::Duration = std::time::Duration::from_mins(4);

/// The jobs of this module.
pub const JOBS: &[JobDeclaration] = &[
    JobDeclaration {
        code: "notify.deliver",
        summary: "Send the notifications of email and push whose time came",
        max_attempts: 3,
        backoff_seconds: 60,
        timeout_seconds: 600,
        concurrency: Some("all"),
        run: deliver,
    },
    JobDeclaration {
        code: ANNOUNCE_JOB,
        summary: "Notify the members of a conversation of a new message",
        max_attempts: 5,
        backoff_seconds: 10,
        timeout_seconds: 300,
        concurrency: None,
        run: announce,
    },
    JobDeclaration {
        code: "notify.message_purge",
        summary: "Purge the messages every member deleted and those older than their campus keeps",
        max_attempts: 3,
        backoff_seconds: 600,
        timeout_seconds: 3600,
        concurrency: Some("all"),
        run: purge,
    },
    JobDeclaration {
        code: "notify.notification_purge",
        summary: "Remove the notifications older than their campus keeps, with their deliveries",
        max_attempts: 3,
        backoff_seconds: 600,
        timeout_seconds: 3600,
        concurrency: Some("all"),
        run: purge_notifications,
    },
];

/// The schedules of this module.
pub const SCHEDULES: &[ScheduleDeclaration] = &[
    ScheduleDeclaration {
        job: "notify.deliver",
        cron: "* * * * *",
        time_zone: "UTC",
    },
    ScheduleDeclaration {
        job: "notify.message_purge",
        cron: "40 3 * * *",
        time_zone: "UTC",
    },
    ScheduleDeclaration {
        job: "notify.notification_purge",
        cron: "10 4 * * *",
        time_zone: "UTC",
    },
];

/// Removes the notifications past their time.
fn purge_notifications(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        run.services.service::<Notify>()?.purge_notifications().await?;
        Ok(())
    })
}

/// Sends what is due.
fn deliver(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        let notify = run.services.service::<Notify>()?;
        notify.deliver_due(run.services, DELIVER_FOR).await?;
        Ok(())
    })
}

/// Tells the members of a conversation about the message of the payload; a payload without one has nothing to do.
fn announce(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        if run.payload["message"].is_null() {
            return Ok(());
        }
        let message: MessageId = serde_json::from_value(run.payload["message"].clone())
            .map_err(|_| Error::validation("notify.job_payload", vec![FieldError::new("message", "type")]))?;
        run.services
            .service::<Notify>()?
            .announce_message(message)
            .await?;
        Ok(())
    })
}

/// Purges the messages nobody keeps.
fn purge(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        run.services.service::<Notify>()?.purge_messages().await?;
        Ok(())
    })
}
