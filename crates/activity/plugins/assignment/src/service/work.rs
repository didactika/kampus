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

//! The work of a person, for that person: what they find, what they save, and handing it in, which is one with saving so
//! that everything it needs is checked in one place.

use kampus_access::{Actor, PrincipalId};
use kampus_activities::{ModuleId, Opened};
use kampus_common::text::{plain_of_rich, sanitise_rich};
use kampus_common::{Clock, Error, ErrorKind, FieldError, Result, SystemClock, Timestamp};
use kampus_files::{File, FileId};
use kampus_module::ServiceContext;
use serde::Deserialize;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::files::{OF_GRADE, OF_WORK};
use super::rules::{self, Stand, closed, is_of, may_take_back};
use super::store::{Kept, Noted};
use super::{MAX_TEXT, author, changed, once_each, person, sql};
use crate::events::HANDED_IN;
use crate::module::NAME;
use crate::permissions::{GRADE, SUBMISSIONS_VIEW, SUBMIT};
use crate::settings::campus;
use crate::{Assignment, Assignments, Closed, Given, HandedInFile, Mine, Rules, State, What};

/// What a person saves.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Saved {
    /// The text.
    #[serde(default)]
    pub text: Option<String>,
    /// The files, in their order: those there were, and those just sent to `activity_assignment.work`. The ones left
    /// out are deleted.
    #[serde(default)]
    #[schemars(length(max = 50))]
    pub files: Vec<FileId>,
    /// Whether they declare that it is their own.
    #[serde(default)]
    pub declared: bool,
    /// Whether they hand it in; an assignment without drafts takes all that is saved as handed in.
    #[serde(default)]
    pub hand_in: bool,
}

/// What is refused, with the field it is in.
fn refused(code: &str, field: &str, rule: &str) -> Error {
    Error::validation(
        format!("activity_assignment.{code}"),
        vec![FieldError::new(field, rule)],
    )
}

/// Refuses work that cannot be changed now.
fn open(closed: Option<Closed>) -> Result<()> {
    let code = match closed {
        None => return Ok(()),
        Some(Closed::NotOpen) => "activity_assignment.not_open",
        Some(Closed::Ended) => "activity_assignment.ended",
        Some(Closed::HandedIn) => "activity_assignment.handed_in",
        Some(Closed::Graded) => "activity_assignment.graded",
    };
    Err(Error::conflict(code))
}

/// A text as it is kept, with how many words it has: none when it says nothing.
fn written(text: Option<&str>) -> Result<Option<(String, usize)>> {
    let Some(text) = text else {
        return Ok(None);
    };
    if text.chars().count() > MAX_TEXT {
        return Err(refused("text_too_long", "text", "max_length").with_param("max", MAX_TEXT.to_string()));
    }
    let text = sanitise_rich(text);
    let words = plain_of_rich(&text).split_whitespace().count();
    Ok((words > 0).then_some((text, words)))
}

/// Refuses files an assignment does not take.
fn fit<'a>(rules: &Rules, files: impl Iterator<Item = &'a HandedInFile>) -> Result<()> {
    for file in files {
        if file.size > rules.max_file_size {
            return Err(refused("file_too_large", "files", "max")
                .with_param("name", file.name.clone())
                .with_param("max", rules.max_file_size.to_string()));
        }
        if !is_of(&file.name, &rules.file_kinds) {
            return Err(refused("file_kind", "files", "one_of")
                .with_param("name", file.name.clone())
                .with_param("kinds", rules.file_kinds.join(", ")));
        }
    }
    Ok(())
}

impl Saved {
    /// Refuses what an assignment does not ask for, whether it is handed in or not.
    fn asked_for(&self, rules: &Rules, words: usize) -> Result<()> {
        if !rules.text && words > 0 {
            return Err(refused("text_not_asked", "text", "other"));
        }
        once_each(&self.files)
    }

    /// Refuses files an assignment does not take: all of them when they are handed in, and in a draft those just sent, so
    /// one that was kept before the assignment asked for less is still saved.
    fn files_fit(
        &self,
        rules: &Rules,
        (there, sent): (&[HandedInFile], &[File]),
        hands_in: bool,
    ) -> Result<()> {
        if !hands_in && sent.is_empty() {
            return Ok(());
        }
        let most = usize::try_from(rules.max_files).unwrap_or(usize::MAX);
        if self.files.len() > most {
            return Err(refused("too_many_files", "files", "max").with_param("max", most.to_string()));
        }
        let new = |file: &&HandedInFile| hands_in || sent.iter().any(|one| one.id == file.id);
        fit(rules, there.iter().filter(new))
    }

    /// Refuses work that is not ready to be handed in.
    fn ready(&self, rules: &Rules, words: usize) -> Result<()> {
        if words == 0 && self.files.is_empty() {
            return Err(refused("empty", "work", "required"));
        }
        if let Some(most) = rules.max_words
            && i64::try_from(words).unwrap_or(i64::MAX) > most
        {
            return Err(refused("too_many_words", "text", "max")
                .with_param("max", most.to_string())
                .with_param("words", words.to_string()));
        }
        if rules.asks_declaration && !self.declared {
            return Err(refused("declaration_needed", "declared", "required"));
        }
        Ok(())
    }
}

impl Assignments {
    /// An assignment as the actor finds it: what it asks for, their work when they hand in, and how everybody stands when
    /// they look at the work of others.
    ///
    /// # Errors
    ///
    /// `not_found` when they do not see it, `permission_denied` when they may not open it yet.
    pub async fn assignment(
        &self,
        actor: &Actor,
        id: ModuleId,
        services: &ServiceContext,
    ) -> Result<Assignment> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        self.found(actor, &opened, services).await
    }

    /// An assignment already opened, as the actor finds it.
    pub(super) async fn found(
        &self,
        actor: &Actor,
        opened: &Opened,
        services: &ServiceContext,
    ) -> Result<Assignment> {
        let scope = opened.module.scope;
        let mut held = [false; 3];
        for (held, permission) in held.iter_mut().zip([SUBMIT, SUBMISSIONS_VIEW, GRADE]) {
            *held = !self
                .access
                .allowed_among_while_frozen(actor, permission, &[scope])
                .await?
                .is_empty();
        }
        let [hands_in, reviews, grades] = held;
        let mut rules = rules::of(&opened.module.settings);
        if rules.asks_declaration && rules.declaration.is_none() {
            let text = self.settings.resolve(campus::DECLARATION, scope).await?.value;
            let text = text.as_str().map(str::trim).filter(|text| !text.is_empty());
            rules.declaration = text.map(str::to_owned);
        }
        let mine = self.mine(actor, (opened, &rules), hands_in).await?;
        let counts = if reviews {
            Some(self.counts(actor, opened, services).await?)
        } else {
            None
        };
        Ok(Assignment {
            rules,
            mine,
            counts,
            grades,
            moves_dates: reviews && self.moves_dates(actor, scope).await?,
        })
    }

    /// The work of the actor, for whoever hands in or has something there.
    async fn mine(
        &self,
        actor: &Actor,
        (opened, rules): (&Opened, &Rules),
        hands_in: bool,
    ) -> Result<Option<Mine>> {
        let now = SystemClock.now();
        let nothing = |closed| Mine {
            work: None,
            version: 0,
            closed,
            may_take_back: false,
            grade: None,
        };
        let empty = hands_in.then(|| nothing(closed(&opened.values, now, Stand::default(), rules.drafts)));
        let Some(me) = person(actor) else {
            return Ok(empty);
        };
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let Some(kept) = self.kept_in(&mut conn, opened.module.id, me).await? else {
            return Ok(empty);
        };
        let files = self.files_in(&mut conn, OF_WORK, kept.id).await?;
        let note = self.last_note_in(&mut conn, kept.id).await?;
        let stand = kept.stand();
        let (submission, version, was_graded) = (kept.id, kept.version, kept.graded_at.is_some());
        drop(conn);
        let grade = if was_graded && self.sees_grade(actor, opened, me).await? {
            self.given(submission, opened.module.id, me).await?
        } else {
            None
        };
        let blank = kept.state == State::Draft && kept.text.is_none() && files.is_empty();
        Ok(Some(Mine {
            work: (!blank).then(|| kept.told(files, note, &opened.values)),
            version,
            closed: closed(&opened.values, now, stand, rules.drafts),
            may_take_back: may_take_back(&opened.values, now, stand),
            grade,
        }))
    }

    /// Whether a person may read their grade: one that waits in the gradebook, or is hidden there, is not told here
    /// either.
    pub(super) async fn sees_grade(
        &self,
        actor: &Actor,
        opened: &Opened,
        account: PrincipalId,
    ) -> Result<bool> {
        if rules::of(&opened.module.settings).max_grade.is_none() {
            return Ok(true);
        }
        match self
            .records
            .modules_with_visible_grade(actor, opened.course, account)
            .await
        {
            Ok(modules) => Ok(modules.contains(&opened.module.id)),
            Err(error) if error.kind() == ErrorKind::PermissionDenied => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// The grade of a person as they read it: what counts in the gradebook, whoever put it there, with what was said.
    async fn given(&self, submission: Uuid, id: ModuleId, account: PrincipalId) -> Result<Option<Given>> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let row = sqlx::query(sql(format!(
            "select id, feedback, graded_at from {} where submission_id = $1",
            self.table("grade")
        )))
        .bind(submission)
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let Some(row) = row else {
            return Ok(None);
        };
        let recorded = self.records.activity_grade_in(&mut conn, id, account).await?;
        Ok(Some(Given {
            value: recorded
                .and_then(|grade| grade.value)
                .map(|value| value.normalize()),
            feedback: row.get("feedback"),
            files: self.files_in(&mut conn, OF_GRADE, row.get("id")).await?,
            graded_at: Timestamp::from_offset_date_time(row.get("graded_at")),
        }))
    }

    /// Saves the work of the actor and, when they hand it in or the assignment has no drafts, hands it in. `version` is
    /// the one it was changed from, 0 for the first. The same work saved again changes nothing. Needs
    /// `activity_assignment.submit`.
    ///
    /// # Errors
    ///
    /// Those of opening it; `conflict` when it cannot change now (`activity_assignment.not_open`, `.ended`, `.handed_in`,
    /// `.graded`); `precondition_failed` (`activity_assignment.changed`) when it changed meanwhile; `validation` for what
    /// it does not ask for (`.text_not_asked`, `.text_too_long`, `.too_many_files`, `.file_too_large`, `.file_kind`, of a
    /// draft only for the files just sent) or is sent twice (`.file_repeated`) and, when it is handed in, for what it lacks (`.empty`, `.too_many_words`, `.declaration_needed`); and those of attaching
    /// a file.
    pub async fn save(
        &self,
        actor: &Actor,
        id: ModuleId,
        (saved, version): (Saved, i32),
        services: &ServiceContext,
    ) -> Result<Assignment> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        self.access.require(actor, SUBMIT, opened.module.scope).await?;
        let me = author(actor)?;
        let rules = rules::of(&opened.module.settings);
        let hands_in = saved.hand_in || !rules.drafts;
        let text = written(saved.text.as_deref())?;
        let words = text.as_ref().map_or(0, |(_, words)| *words);
        saved.asked_for(&rules, words)?;
        let mut tx = self.db.begin().await?;
        self.wait_in(&mut tx, id, me).await?;
        let kept = self.kept_in(&mut tx, id, me).await?;
        let text = text.as_ref().map(|(text, _)| text.as_str());
        if let Some(kept) = &kept
            && self.is_same_in(&mut tx, kept, (&saved, text), hands_in).await?
        {
            drop(tx);
            return self.found(actor, &opened, services).await;
        }
        let now = SystemClock.now();
        let stand = kept.as_ref().map_or_else(Stand::default, Kept::stand);
        open(closed(&opened.values, now, stand, rules.drafts))?;
        if kept.as_ref().map_or(0, |kept| kept.version) != version {
            return Err(changed());
        }
        if hands_in {
            saved.ready(&rules, words)?;
        }
        let submission = self.put_in(&mut tx, (id, me), kept.as_ref()).await?;
        let sent = self
            .keep_files_in(&mut tx, (OF_WORK, submission), &saved.files, me)
            .await?;
        let there = self.files_in(&mut tx, OF_WORK, submission).await?;
        saved.files_fit(&rules, (&there, &sent), hands_in)?;
        sqlx::query(sql(format!(
            "update {} set text = $2, words = $3, declared_at = case when $4 then coalesce(declared_at, $5) end,
                 state = case when $6 then 'submitted' else state end,
                 handed_in_at = case when $6 then greatest($5, (select g.graded_at + interval '1 microsecond' from {} g
                         where g.submission_id = $1)) else handed_in_at end,
                 changed_at = $5 where id = $1",
            self.table("submission"),
            self.table("grade")
        )))
        .bind(submission)
        .bind(text)
        .bind(i32::try_from(words).unwrap_or(i32::MAX))
        .bind(saved.declared)
        .bind(now.as_offset_date_time())
        .bind(hands_in)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if hands_in {
            self.note_in(&mut tx, submission, (What::HandedIn, me), Noted::default())
                .await?;
            self.progress.notify_submission_in(&mut tx, id, me).await?;
            self.publish_in(&mut tx, HANDED_IN, &opened, (me, me)).await?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        self.found(actor, &opened, services).await
    }

    /// Takes back what the actor handed in, which is a draft again until they hand it in: while the assignment is open and
    /// nobody graded it. Needs `activity_assignment.submit`.
    ///
    /// # Errors
    ///
    /// Those of opening it, and `conflict` (`activity_assignment.nothing_to_take_back`) when there is nothing handed in or
    /// it is too late, (`activity_assignment.graded`) when it was graded.
    pub async fn take_back(
        &self,
        actor: &Actor,
        id: ModuleId,
        services: &ServiceContext,
    ) -> Result<Assignment> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        self.access.require(actor, SUBMIT, opened.module.scope).await?;
        let me = author(actor)?;
        let mut tx = self.db.begin().await?;
        self.wait_in(&mut tx, id, me).await?;
        let kept = self
            .kept_in(&mut tx, id, me)
            .await?
            .filter(|kept| kept.state == State::Submitted)
            .ok_or_else(|| Error::conflict("activity_assignment.nothing_to_take_back"))?;
        open(closed(&opened.values, SystemClock.now(), kept.stand(), false))?;
        sqlx::query(sql(format!(
            "update {} set state = 'draft', handed_in_at = null, changed_at = now(), version = version + 1 where id = $1",
            self.table("submission")
        )))
        .bind(kept.id)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.note_in(&mut tx, kept.id, (What::TakenBack, me), Noted::default())
            .await?;
        self.progress.withdraw_submission_in(&mut tx, id, me).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.found(actor, &opened, services).await
    }

    /// Whether what is saved is what there is already, as when an answer was lost and it is sent again.
    async fn is_same_in(
        &self,
        conn: &mut PgConnection,
        kept: &Kept,
        (saved, text): (&Saved, Option<&str>),
        hands_in: bool,
    ) -> Result<bool> {
        if hands_in != (kept.state == State::Submitted)
            || kept.text.as_deref() != text
            || kept.declared_at.is_some() != saved.declared
        {
            return Ok(false);
        }
        let files = self.files_in(conn, OF_WORK, kept.id).await?;
        Ok(files.iter().map(|file| &file.id).eq(saved.files.iter()))
    }

    /// The row of the work of somebody with a version more, which is made when there is none.
    pub(super) async fn put_in(
        &self,
        conn: &mut PgConnection,
        (id, account): (ModuleId, PrincipalId),
        kept: Option<&Kept>,
    ) -> Result<Uuid> {
        if let Some(kept) = kept {
            sqlx::query(sql(format!(
                "update {} set version = version + 1 where id = $1",
                self.table("submission")
            )))
            .bind(kept.id)
            .execute(conn)
            .await
            .map_err(kampus_db::classify)?;
            return Ok(kept.id);
        }
        let submission = Uuid::now_v7();
        sqlx::query(sql(format!(
            "insert into {} (id, course_module_id, account_id) values ($1, $2, $3)",
            self.table("submission")
        )))
        .bind(submission)
        .bind(id.as_uuid())
        .bind(account.as_uuid())
        .execute(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(submission)
    }
}
