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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Reports taken to a file: what the file says, with the rights of whoever asked when it is written, how long it stays
//! and who reads it.

use kampus_access::{Actor, Value};
use kampus_common::{ErrorKind, PageRequest};
use kampus_module::{PrivacyRun, ReportChoices};
use kampus_reports::permissions::EXPORT;
use kampus_reports::{Export, ExportState};
use serde_json::json;
use uuid::Uuid;

use crate::world::{LENT, World, who, world};

/// The report of the campus.
const LENT_REPORT: &str = "library.lent";

impl World {
    /// Asks for the books lent in a file.
    async fn asked(&self, actor: &Actor, search: Option<&str>) -> kampus_common::Result<Export> {
        let choices = ReportChoices {
            search: search.map(str::to_owned),
            ..ReportChoices::default()
        };
        self.reports
            .request_export(actor, (self.campus, LENT_REPORT), &choices)
            .await
    }

    /// Writes the files that wait and gives those of somebody, the latest first.
    async fn written(&self, actor: &Actor) -> Vec<Export> {
        self.reports.run_exports(&self.services).await.unwrap();
        self.reports.exports(actor, self.campus).await.unwrap()
    }

    /// The content of a file.
    async fn content(&self, file: Uuid) -> String {
        let read = self
            .files
            .content_for_module(kampus_files::FileId::from_uuid(file))
            .await
            .unwrap();
        String::from_utf8(read.1.to_vec()).unwrap()
    }

    /// Whether somebody may read a file.
    async fn reads(&self, file: Uuid, actor: &Actor) -> bool {
        self.reports
            .export_readable(file, Some(who(actor).as_uuid()))
            .await
            .unwrap()
    }

    /// A manager of the campus, who reads its reports.
    async fn manager(&self) -> Actor {
        self.somebody("manager", self.campus).await
    }
}

#[tokio::test]
async fn a_file_holds_every_row_with_its_titles_and_nothing_a_spreadsheet_would_run() {
    let w = world().await;
    w.set("customise.time_zone", json!("Europe/Madrid")).await;
    let asked = w.asked(&w.admin, None).await.unwrap();
    assert_eq!((asked.state, asked.file), (ExportState::Pending, None));
    let written = w.written(&w.admin).await;
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].id, asked.id);
    assert_eq!(
        (written[0].state, written[0].rows),
        (ExportState::Completed, Some(450))
    );
    let text = w.content(written[0].file.unwrap()).await;
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), LENT + 1);
    assert_eq!(
        lines[0],
        "\u{feff}Account,Person,Title,State,Size (bytes),Lent,Month,Read"
    );
    assert_eq!(
        lines[1],
        "00000000-0000-0000-0000-000000000000,Ana Pérez,'=Book 0,Late,2048,2026-03-02 00:30,2026-03,1 of 3",
        "the title begins as a formula does, and the instant is of the day it was in the campus"
    );
    assert!(
        lines[2].contains("Nothing recorded since 2026-03-02 00:30"),
        "{}",
        lines[2]
    );
    assert!(lines[LENT].contains("=Book 449"));
    w.drop().await;
}

#[tokio::test]
async fn a_file_is_written_with_the_rights_there_are_then_and_one_that_fails_stops_no_other() {
    let w = world().await;
    let manager = w.manager().await;
    w.asked(&manager, None).await.unwrap();
    w.asked(&w.admin, Some("nothing is lent here")).await.unwrap();
    w.asked(&w.admin, Some("ana")).await.unwrap();
    let role = w.role("manager").await;
    let holds = async |value: Option<Value>| {
        w.access
            .set_override(
                &w.admin,
                w.campus,
                role,
                kampus_identity::permissions::ACCOUNT_READ,
                value,
            )
            .await
            .unwrap();
    };
    holds(Some(Value::Deny)).await;
    let written = w.written(&w.admin).await;
    let states: Vec<_> = written
        .iter()
        .map(|export| {
            (
                export.choices.search.as_deref(),
                export.state,
                export.error.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        states,
        [
            (Some("ana"), ExportState::Completed, None),
            (
                Some("nothing is lent here"),
                ExportState::Failed,
                Some("library.closed")
            ),
        ]
    );
    let refused = w.asked(&manager, None).await.unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::PermissionDenied);
    let refused = w.reports.exports(&manager, w.campus).await.unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::PermissionDenied);
    holds(None).await;
    let theirs = w.reports.exports(&manager, w.campus).await.unwrap();
    assert_eq!(
        (theirs.len(), theirs[0].state, theirs[0].error.as_deref()),
        (1, ExportState::Failed, Some("access.denied"))
    );
    w.drop().await;
}

#[tokio::test]
async fn a_file_is_read_only_by_whoever_asked_while_they_may_read_the_report() {
    let w = world().await;
    let manager = w.manager().await;
    w.asked(&manager, None).await.unwrap();
    let file = w.written(&manager).await[0].file.unwrap();
    assert!(w.reads(file, &manager).await);
    assert!(!w.reads(file, &w.admin).await, "not even an administrator");
    assert!(!w.reports.export_readable(file, None).await.unwrap());
    let role = w.role("manager").await;
    w.access
        .set_override(&w.admin, w.campus, role, EXPORT, Some(Value::Deny))
        .await
        .unwrap();
    assert!(!w.reads(file, &manager).await);
    let refused = w.asked(&manager, None).await.unwrap_err();
    assert_eq!(
        refused.kind(),
        ErrorKind::PermissionDenied,
        "reading is not taking"
    );
    let read = w
        .reports
        .read(
            &manager,
            (w.campus, LENT_REPORT),
            &ReportChoices::default(),
            &PageRequest::default(),
            &w.services,
        )
        .await;
    assert!(read.is_ok());
    w.drop().await;
}

#[tokio::test]
async fn a_person_waits_for_five_files_at_most_and_each_goes_after_a_week() {
    let w = world().await;
    for _ in 0..5 {
        w.asked(&w.admin, None).await.unwrap();
    }
    let refused = w.asked(&w.admin, None).await.unwrap_err();
    assert_eq!(refused.code(), "reports.exports_waiting");
    let written = w.written(&w.admin).await;
    assert_eq!(written.len(), 5);
    w.asked(&w.admin, None).await.unwrap();
    assert_eq!(w.reports.expire_exports(&w.services).await.unwrap(), 0);
    let file = written[0].file.unwrap();
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "update {}.export set expires_at = now() - interval '1 second' where file_id is not null",
        w.db.prefix().schema("reports")
    )))
    .execute(w.db.pool())
    .await
    .unwrap();
    assert!(!w.reads(file, &w.admin).await);
    assert_eq!(w.reports.expire_exports(&w.services).await.unwrap(), 5);
    assert_eq!(
        w.kept().await.into_iter().collect::<Vec<_>>(),
        [("pending".to_owned(), 1)]
    );
    let gone = w
        .files
        .content_for_module(kampus_files::FileId::from_uuid(file))
        .await;
    assert!(gone.is_err());
    w.drop().await;
}

#[tokio::test]
async fn a_file_that_cannot_go_stays_with_what_was_asked_and_holds_no_other() {
    let w = world().await;
    for _ in 0..3 {
        w.asked(&w.admin, None).await.unwrap();
    }
    let held = w.written(&w.admin).await[1].file.unwrap();
    let (reports, files) = (w.db.prefix().schema("reports"), w.db.prefix().schema("files"));
    let run = async |statement: String| {
        sqlx::raw_sql(sqlx::AssertSqlSafe(statement))
            .execute(w.db.pool())
            .await
            .unwrap();
    };
    run(format!(
        "update {reports}.export set expires_at = now() - interval '1 second';
         create function {files}.refuse() returns trigger language plpgsql as $$ begin raise exception 'held'; end $$;
         create trigger held before delete on {files}.file for each row when (old.id = '{held}')
         execute function {files}.refuse()"
    ))
    .await;
    assert!(
        w.reports.expire_exports(&w.services).await.is_err(),
        "the job is told, and tries again"
    );
    let left = || async { w.kept().await.into_values().sum::<i64>() };
    assert_eq!(left().await, 1, "the others went");
    assert_ne!(w.content(held).await, "");
    let erase = || {
        (kampus_reports::privacy::HANDLERS[0].erase)(PrivacyRun {
            category: "reports.exports",
            account: who(&w.admin).as_uuid(),
            services: &w.services,
            purge: false,
        })
    };
    assert!(erase().await.is_err(), "nobody is told it was erased");
    assert_eq!(left().await, 1);
    run(format!("drop trigger held on {files}.file")).await;
    let erased = erase().await.unwrap();
    assert_eq!((erased["erased"]["export"].as_i64(), left().await), (Some(1), 0));
    w.drop().await;
}

#[tokio::test]
async fn what_a_person_took_to_a_file_is_exported_and_erased_with_them() {
    let w = world().await;
    w.asked(&w.admin, Some("ana")).await.unwrap();
    let file = w.written(&w.admin).await[0].file.unwrap();
    let handler = &kampus_reports::privacy::HANDLERS[0];
    let run = |account: Uuid| PrivacyRun {
        category: handler.code,
        account,
        services: &w.services,
        purge: false,
    };
    let told = (handler.export)(run(who(&w.admin).as_uuid())).await.unwrap();
    assert_eq!(told["export"][0]["report"], LENT_REPORT);
    assert_eq!(told["export"][0]["choices"]["search"], "ana");
    let others = (handler.export)(run(who(&w.learner).as_uuid())).await.unwrap();
    assert_eq!(others["export"], json!([]));
    (handler.erase)(run(who(&w.admin).as_uuid())).await.unwrap();
    assert!(w.kept().await.is_empty());
    assert!(
        w.files
            .content_for_module(kampus_files::FileId::from_uuid(file))
            .await
            .is_err()
    );
    w.drop().await;
}
