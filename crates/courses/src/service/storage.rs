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
// @package   kampus-courses
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What the files of the courses of a campus take, for the report of storage.

use std::collections::HashMap;

use kampus_access::ScopeId;
use kampus_files::Files;
use kampus_module::{ReportAsk, ReportCell, ReportFuture, ReportPage};

use crate::{Courses, Named};

/// Reads the report: the courses of the campus with files, or those of a search, the one that takes most first.
pub(crate) fn report(ask: ReportAsk<'_>) -> ReportFuture<'_> {
    Box::pin(async move {
        let campus = ScopeId::from_uuid(ask.campus);
        let courses: HashMap<ScopeId, Named> = ask
            .services
            .service::<Courses>()?
            .courses_of(campus, ask.choices.search.as_deref())
            .await?
            .into_iter()
            .map(|course| (course.scope, course))
            .collect();
        let scopes: Vec<ScopeId> = courses.keys().copied().collect();
        let found = ask
            .services
            .service::<Files>()?
            .largest_among(&scopes, ask.page)
            .await?;
        let rows = found
            .items
            .into_iter()
            .filter_map(|(scope, quota)| {
                let named = courses.get(&scope)?;
                Some(vec![
                    ReportCell::Course {
                        course: named.course?.as_uuid(),
                        title: named.name.clone(),
                    },
                    ReportCell::Bytes {
                        bytes: quota.used_bytes,
                    },
                    quota
                        .limit_bytes
                        .map_or(ReportCell::Empty, |bytes| ReportCell::Bytes { bytes }),
                ])
            })
            .collect();
        Ok(ReportPage {
            rows,
            next: found.next,
            total: None,
        })
    })
}
