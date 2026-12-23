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
// @package   kampus-customise
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The jobs of customisation, run by the task runner: discarding the own arrangements of the pages a page template
//! reaches, and removing the runs of rules and the imports past their retention, every night.

use kampus_common::{Error, FieldError};
use kampus_module::{JobDeclaration, JobFuture, JobRun, ScheduleDeclaration};

use crate::service::template::APPLY_JOB;
use crate::{Customise, TemplateId};

/// The jobs of customisation.
pub const JOBS: &[JobDeclaration] = &[
    JobDeclaration {
        code: APPLY_JOB,
        summary: "Discard the own arrangements of the pages a page template reaches",
        max_attempts: 5,
        backoff_seconds: 60,
        timeout_seconds: 1800,
        concurrency: Some("template"),
        run: apply_template,
    },
    JobDeclaration {
        code: "customise.purge",
        summary: "Remove the runs of rules and the imports of packages past their retention",
        max_attempts: 3,
        backoff_seconds: 300,
        timeout_seconds: 1800,
        concurrency: Some("all"),
        run: purge,
    },
];

/// The schedules of customisation.
pub const SCHEDULES: &[ScheduleDeclaration] = &[ScheduleDeclaration {
    job: "customise.purge",
    cron: "15 4 * * *",
    time_zone: "UTC",
}];

/// Removes what is past its retention.
fn purge(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        run.services.service::<Customise>()?.purge().await?;
        Ok(())
    })
}

/// Discards the own arrangements of the pages the template of the payload reaches; a retry does again only what is
/// left, and a payload that names no template has nothing to do.
fn apply_template(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        if run.payload["template"].is_null() {
            return Ok(());
        }
        let template: TemplateId = serde_json::from_value(run.payload["template"].clone()).map_err(|_| {
            Error::validation("customise.job_payload", vec![FieldError::new("template", "type")])
        })?;
        let actor = run.payload["actor"]
            .as_str()
            .and_then(|a| uuid::Uuid::parse_str(a).ok());
        run.services
            .service::<Customise>()?
            .run_apply(template, actor)
            .await?;
        Ok(())
    })
}
