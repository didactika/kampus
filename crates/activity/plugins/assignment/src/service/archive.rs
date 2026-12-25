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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! The work of the people of a list in one file, a folder for each: what they wrote and the files they handed in.

use std::collections::{HashMap, HashSet};

use kampus_access::Actor;
use kampus_activities::ModuleId;
use kampus_common::{Error, PageRequest, Result, Timestamp};
use kampus_files::archive::{Download, Entry, Inside};
use kampus_files::support::names::{name_of, numbered};
use kampus_files::{Content, FileId};
use kampus_module::ServiceContext;
use sqlx::Row;
use uuid::Uuid;

use super::sql;
use crate::module::NAME;
use crate::{Assignments, Listing};

/// The names already used, whatever their case, as some systems tell no difference.
#[derive(Default)]
struct Names(HashSet<String>);

impl Names {
    /// A name nothing else has: the one given or, when it is taken, the first of those `nth` makes that is not.
    fn one(&mut self, name: String, nth: impl Fn(&str, usize) -> String) -> String {
        if self.0.insert(name.to_lowercase()) {
            return name;
        }
        let mut n = 2;
        loop {
            let other = nth(&name, n);
            if self.0.insert(other.to_lowercase()) {
                return other;
            }
            n += 1;
        }
    }
}

/// A text as a page of its own.
fn page(author: &str, text: &str) -> String {
    let author = author.replace('&', "&amp;").replace('<', "&lt;");
    format!(
        "<!doctype html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>{author}</title>\n</head>\n<body>\n{text}\n</body>\n</html>\n"
    )
}

impl Assignments {
    /// The work of the people [`Assignments::workers`] lists, all of them, in one file made as it is read: what they may
    /// still change is not in it. Needs `activity_assignment.submissions.view`.
    ///
    /// # Errors
    ///
    /// Those of [`Assignments::workers`], and `conflict` (`activity_assignment.nothing_to_download`) when none of them has
    /// anything to read.
    pub async fn archive(
        &self,
        actor: &Actor,
        id: ModuleId,
        listing: &Listing,
        services: &ServiceContext,
    ) -> Result<Download> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        let mut people = self
            .listed(actor, &opened, (listing, &PageRequest::whole()), services)
            .await?
            .items;
        people.retain(|person| person.work_version > 0);
        if people.is_empty() {
            return Err(Error::conflict("activity_assignment.nothing_to_download"));
        }
        let accounts: Vec<Uuid> = people.iter().map(|person| person.key).collect();
        let rows = sqlx::query(sql(format!(
            "select s.account_id, s.text, coalesce(s.handed_in_at, s.changed_at) as at,
                    array(select f.file_id from {} f where f.submission_id = s.id order by f.position, f.id) as files
             from {} s where s.course_module_id = $1 and s.account_id = any($2)",
            self.table("submission_file"),
            self.table("submission")
        )))
        .bind(id.as_uuid())
        .bind(&accounts)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut work: HashMap<Uuid, _> = rows
            .iter()
            .map(|row| {
                let text: Option<String> = row.get("text");
                let files: Vec<Uuid> = row.get("files");
                let at = Timestamp::from_offset_date_time(row.get("at"));
                (row.get("account_id"), (text, files, at))
            })
            .collect();
        let ids: Vec<FileId> = work
            .values()
            .flat_map(|(_, files, _)| files.iter().copied().map(FileId::from_uuid))
            .collect();
        let mut contents: HashMap<Uuid, Content> = self
            .files
            .contents_among(&ids)
            .await?
            .into_iter()
            .map(|content| (content.file.id.as_uuid(), content))
            .collect();
        let mut entries = Vec::new();
        let mut folders = Names::default();
        for person in people {
            let Some((text, files, at)) = work.remove(&person.key) else {
                continue;
            };
            let folder = folders.one(name_of(&person.name), |name, n| format!("{name} ({n})"));
            let mut names = Names::default();
            let mut put = |name: &str, inside| {
                let name = names.one(name_of(name), numbered);
                entries.push(Entry {
                    path: format!("{folder}/{name}"),
                    at,
                    inside,
                });
            };
            for content in files.iter().filter_map(|file| contents.remove(file)) {
                let name = content.file.name.clone();
                put(&name, Inside::File(Box::new(content)));
            }
            if let Some(text) = text {
                put("text.html", Inside::Text(page(&person.name, &text)));
            }
        }
        Ok(self.files.archive(&name_of(&opened.module.title), entries))
    }
}
