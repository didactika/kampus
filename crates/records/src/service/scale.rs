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
// @package   kampus-records
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Scales and letter sets: lists of items and bands of percentages defined in a scope and available there
//! and below. A new version is a new row; a record keeps the version it was set up with.

use std::collections::{BTreeSet, HashMap, HashSet};

use kampus_access::{Actor, ScopeId};
use kampus_common::text::fold::fold;
use kampus_common::{Error, Result};
use kampus_courses::{Course, CourseId};
use rust_decimal::Decimal;
use sqlx::{PgConnection, Row};

use super::problem;
use crate::permissions::{MANAGE, VIEW_OWN};
use crate::support::letters::letter_for;
use crate::{
    Band, GradeType, LetterSet, LetterSetId, RecordFields, Records, Scale, ScaleFields, ScaleId, sql,
};

/// The most items of a scale.
const ITEMS_LIMIT: usize = 50;

/// The most characters of an item or a letter.
const TEXT_LIMIT: usize = 60;

/// The most characters of the name of a scale.
const NAME_LIMIT: usize = 60;

/// The most characters of the code of a scale.
const CODE_LIMIT: usize = 40;

/// Whether a text may be the code of a scale.
fn is_code(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= CODE_LIMIT
        && code
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// The code a name gives among those taken: its letters and digits without accents, its words joined with underscores,
/// and a number when another scale has it. A name without a letter of the Latin alphabet or a digit gives `scale`.
fn code_from(name: &str, taken: &HashSet<String>) -> String {
    let folded = fold(name);
    let words: Vec<&str> = folded
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let mut code = words.join("_");
    if code.is_empty() {
        "scale".clone_into(&mut code);
    }
    code.truncate(CODE_LIMIT);
    let free = |candidate: &String| !taken.contains(candidate);
    std::iter::once(code.clone())
        .chain((2..=taken.len() + 2).map(|n| {
            let number = format!("_{n}");
            let stem = &code[..code.len().min(CODE_LIMIT - number.len())];
            format!("{stem}{number}")
        }))
        .find(free)
        .unwrap_or(code)
}

/// A scale from its row.
fn scale(row: &sqlx::postgres::PgRow) -> Scale {
    Scale {
        id: ScaleId::from_uuid(row.get("id")),
        scope: ScopeId::from_uuid(row.get("scope_id")),
        code: row.get("code"),
        name: row.get("name"),
        version: row.get("version"),
        items: row.get("items"),
    }
}

impl Records {
    /// The scopes from the one given up to the root, nearest first.
    async fn chain_in(&self, conn: &mut PgConnection, scope: ScopeId) -> Result<Vec<ScopeId>> {
        Ok(self
            .access
            .path(conn, scope)
            .await?
            .into_iter()
            .map(|p| p.id)
            .collect())
    }

    /// Fails unless the actor may look at what is defined in a scope: whoever sees records there or
    /// configures them; in a course, only who enters it.
    async fn require_definitions(&self, actor: &Actor, scope: ScopeId) -> Result<()> {
        if !self.courses.enters(actor, scope).await? {
            return Err(Error::not_found("access.scope_not_found"));
        }
        if self.access.check(actor, VIEW_OWN, scope).await?.allowed {
            return Ok(());
        }
        self.access.require(actor, MANAGE, scope).await
    }

    /// Defines a scale in a scope; needs `records.manage` in the scope. With a code, it is the next version of the
    /// scale the scope has with it, or its own definition of one from above; without one it is a new scale, whose code
    /// comes from its name and is not that of any scale of the scope or above, so it hides none.
    ///
    /// # Errors
    ///
    /// `permission_denied`, `validation` (`records.scale_invalid`): a name of 1 to 60 characters, a code of lowercase
    /// letters, digits and underscores, and two to fifty different items.
    pub async fn define_scale(&self, actor: &Actor, scope: ScopeId, fields: ScaleFields) -> Result<Scale> {
        self.access.require(actor, MANAGE, scope).await?;
        let items: Vec<String> = fields.items.iter().map(|i| i.trim().to_owned()).collect();
        let name = fields.name.trim();
        let mut problems = Vec::new();
        if name.is_empty() || name.chars().count() > NAME_LIMIT {
            problems.push(problem("name", "length"));
        }
        if fields.code.as_deref().is_some_and(|c| !is_code(c)) {
            problems.push(problem("code", "format"));
        }
        let different: HashSet<&String> = items.iter().collect();
        if items.len() < 2 || items.len() > ITEMS_LIMIT {
            problems.push(problem("items", "count"));
        }
        if different.len() != items.len()
            || items
                .iter()
                .any(|i| i.is_empty() || i.chars().count() > TEXT_LIMIT)
        {
            problems.push(problem("items", "different_and_short"));
        }
        if !problems.is_empty() {
            return Err(Error::validation("records.scale_invalid", problems));
        }
        let mut tx = self.db.begin().await?;
        self.versioning_in(&mut tx, "scale", scope).await?;
        let code = match fields.code {
            Some(code) => code,
            None => self.new_code_in(&mut tx, scope, name).await?,
        };
        let row = sqlx::query(sql(format!(
            "insert into {t} (id, scope_id, code, name, version, items)
             select $1, $2, $3, $5, coalesce(max(version), 0) + 1, $4 from {t} where scope_id = $2 and code = $3
             returning id, scope_id, code, name, version, items",
            t = self.table("scale")
        )))
        .bind(ScaleId::generate().as_uuid())
        .bind(scope.as_uuid())
        .bind(&code)
        .bind(&items)
        .bind(name)
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(scale(&row))
    }

    /// The code of a new scale of a scope, from its name: no scale of the scope or above has it, nor had it.
    async fn new_code_in(&self, conn: &mut PgConnection, scope: ScopeId, name: &str) -> Result<String> {
        let chain = self.chain_in(conn, scope).await?;
        let taken: Vec<String> = sqlx::query_scalar(sql(format!(
            "select distinct code from {} where scope_id = any($1)",
            self.table("scale")
        )))
        .bind(chain.iter().map(ScopeId::as_uuid).collect::<Vec<_>>())
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(code_from(name, &taken.into_iter().collect()))
    }

    /// Makes the definitions of a scope come one after another, so two people who define one at once get two versions.
    async fn versioning_in(&self, conn: &mut PgConnection, table: &str, scope: ScopeId) -> Result<()> {
        sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("{}:{scope}", self.table(table)))
            .execute(conn)
            .await
            .map(drop)
            .map_err(kampus_db::classify)
    }

    /// Stops offering a scale a scope defines, so the one of the scope above with its code, if any, is offered again;
    /// needs `records.manage` in the scope. The records that grade with one of its versions keep it, and defining the
    /// code again adds the next version.
    ///
    /// # Errors
    ///
    /// `permission_denied`, `not_found` (`records.scale_not_found`) for a code the scope does not offer.
    pub async fn withdraw_scale(&self, actor: &Actor, scope: ScopeId, code: &str) -> Result<()> {
        self.access.require(actor, MANAGE, scope).await?;
        let withdrawn = sqlx::query(sql(format!(
            "update {} set withdrawn_at = now() where scope_id = $1 and code = $2 and withdrawn_at is null",
            self.table("scale")
        )))
        .bind(scope.as_uuid())
        .bind(code)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        if withdrawn == 0 {
            return Err(Error::not_found("records.scale_not_found"));
        }
        Ok(())
    }

    /// Removes the letters a scope defines, so those of the scope above, if any, apply again; needs `records.manage` in
    /// the scope.
    ///
    /// # Errors
    ///
    /// `permission_denied`, `not_found` (`records.letters_not_found`) for a scope without letters of its own.
    pub async fn remove_letters(&self, actor: &Actor, scope: ScopeId) -> Result<()> {
        self.access.require(actor, MANAGE, scope).await?;
        let removed = sqlx::query(sql(format!(
            "delete from {} where scope_id = $1",
            self.table("letter_set")
        )))
        .bind(scope.as_uuid())
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        if removed == 0 {
            return Err(Error::not_found("records.letters_not_found"));
        }
        Ok(())
    }

    /// Some versions of scales, whoever asks.
    pub(crate) async fn scales_by_id(&self, ids: &[uuid::Uuid]) -> Result<Vec<Scale>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let rows = sqlx::query(sql(format!(
            "select id, scope_id, code, name, version, items from {} where id = any($1) order by code, version, id",
            self.table("scale")
        )))
        .bind(ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(scale).collect())
    }

    /// The scales available in a scope, by name: the latest version of each code defined there or above, the nearest
    /// definition winning.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope, `permission_denied`.
    pub async fn scales_in(&self, actor: &Actor, scope: ScopeId) -> Result<Vec<Scale>> {
        self.require_definitions(actor, scope).await?;
        self.available_scales(scope).await
    }

    /// The scales available in a scope, whoever asks.
    async fn available_scales(&self, scope: ScopeId) -> Result<Vec<Scale>> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let chain = self.chain_in(&mut conn, scope).await?;
        let rows = sqlx::query(sql(format!(
            "select id, scope_id, code, name, version, items from {} where scope_id = any($1) and withdrawn_at is null
             order by version desc, code",
            self.table("scale")
        )))
        .bind(chain.iter().map(ScopeId::as_uuid).collect::<Vec<_>>())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let all: Vec<Scale> = rows.iter().map(scale).collect();
        let mut seen = HashSet::new();
        let mut found = Vec::new();
        for at in &chain {
            for candidate in all.iter().filter(|s| s.scope == *at) {
                if seen.insert(candidate.code.clone()) {
                    found.push(candidate.clone());
                }
            }
        }
        found.sort_by_cached_key(|s| (fold(&s.name), s.code.clone()));
        Ok(found)
    }

    /// The scales available in a course.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`.
    pub async fn scales_of_course(&self, actor: &Actor, course: CourseId) -> Result<Vec<Scale>> {
        let course = self.courses.course(course).await?;
        self.require_view(actor, &course).await?;
        self.available_scales(course.scope).await
    }

    /// The version of a scale a course may use: it is defined in the course or above.
    async fn scale_for_course_in(
        &self,
        conn: &mut PgConnection,
        course: &Course,
        id: ScaleId,
    ) -> Result<Scale> {
        let chain = self.chain_in(conn, course.scope).await?;
        sqlx::query(sql(format!(
            "select id, scope_id, code, name, version, items from {} where id = $1 and scope_id = any($2)",
            self.table("scale")
        )))
        .bind(id.as_uuid())
        .bind(chain.iter().map(ScopeId::as_uuid).collect::<Vec<_>>())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .map(|row| scale(&row))
        .ok_or_else(|| Error::not_found("records.scale_not_found"))
    }

    /// The fields of a record with what its type decides: a scale record takes the range of its scale,
    /// from the first item to the last, and only a scale record has a scale.
    pub(crate) async fn prepared_in(
        &self,
        conn: &mut PgConnection,
        course: &Course,
        mut fields: RecordFields,
    ) -> Result<RecordFields> {
        match (fields.grade_type, fields.scale) {
            (GradeType::Scale, Some(id)) => {
                let found = self.scale_for_course_in(conn, course, id).await?;
                fields.min = Decimal::ONE;
                fields.max = Decimal::from(found.items.len());
            }
            (GradeType::Scale, None) => {
                return Err(Error::validation(
                    "records.record_invalid",
                    vec![problem("scale", "required")],
                ));
            }
            (_, Some(_)) => {
                return Err(Error::validation(
                    "records.record_invalid",
                    vec![problem("scale", "unused")],
                ));
            }
            (_, None) => {}
        }
        Ok(fields)
    }

    /// Defines the letter set of a scope as its next version; needs `records.manage` in the scope.
    ///
    /// # Errors
    ///
    /// `permission_denied`, `validation` (`records.letters_invalid`): one to twenty bands from 0 to 100, one
    /// of them starting at 0, with different percentages and short letters.
    pub async fn define_letters(&self, actor: &Actor, scope: ScopeId, bands: Vec<Band>) -> Result<LetterSet> {
        self.access.require(actor, MANAGE, scope).await?;
        let bands: Vec<Band> = bands
            .into_iter()
            .map(|b| Band {
                min_percent: b.min_percent.round_dp(5),
                letter: b.letter.trim().to_owned(),
            })
            .collect();
        let mut problems = Vec::new();
        let percentages: HashSet<Decimal> = bands.iter().map(|b| b.min_percent).collect();
        if bands.is_empty() || bands.len() > 20 || percentages.len() != bands.len() {
            problems.push(problem("bands", "count_and_different"));
        }
        if bands
            .iter()
            .any(|b| b.min_percent < Decimal::ZERO || b.min_percent > Decimal::ONE_HUNDRED)
        {
            problems.push(problem("min_percent", "range"));
        }
        if !bands.iter().any(|b| b.min_percent == Decimal::ZERO) {
            problems.push(problem("bands", "from_zero"));
        }
        if bands
            .iter()
            .any(|b| b.letter.is_empty() || b.letter.chars().count() > TEXT_LIMIT)
        {
            problems.push(problem("letter", "length"));
        }
        if !problems.is_empty() {
            return Err(Error::validation("records.letters_invalid", problems));
        }
        let mut tx = self.db.begin().await?;
        self.versioning_in(&mut tx, "letter_set", scope).await?;
        let id: uuid::Uuid = sqlx::query_scalar(sql(format!(
            "insert into {t} (id, scope_id, version)
             select $1, $2, coalesce(max(version), 0) + 1 from {t} where scope_id = $2 returning id",
            t = self.table("letter_set")
        )))
        .bind(LetterSetId::generate().as_uuid())
        .bind(scope.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        for band in &bands {
            sqlx::query(sql(format!(
                "insert into {} (letter_set_id, min_percent, letter) values ($1, $2, $3)",
                self.table("letter_band")
            )))
            .bind(id)
            .bind(band.min_percent)
            .bind(&band.letter)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        self.letter_set_by_id(id)
            .await?
            .ok_or_else(|| Error::not_found("records.letters_not_found"))
    }

    /// A letter set with its bands, from the highest percentage down.
    async fn letter_set_by_id(&self, id: uuid::Uuid) -> Result<Option<LetterSet>> {
        let rows = sqlx::query(sql(format!(
            "select s.id, s.scope_id, s.version, b.min_percent, b.letter from {} s join {} b on b.letter_set_id = s.id
             where s.id = $1 order by b.min_percent desc",
            self.table("letter_set"),
            self.table("letter_band")
        )))
        .bind(id)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.first().map(|set| LetterSet {
            id: LetterSetId::from_uuid(set.get("id")),
            scope: ScopeId::from_uuid(set.get("scope_id")),
            version: set.get("version"),
            bands: rows
                .iter()
                .map(|b| Band {
                    min_percent: b.get::<Decimal, _>("min_percent").normalize(),
                    letter: b.get("letter"),
                })
                .collect(),
        }))
    }

    /// The letter set that applies in each of some scopes, as [`Records::applicable_letters`] answers for one, in two
    /// queries; a scope without one is left out.
    pub(crate) async fn letters_among(
        &self,
        conn: &mut PgConnection,
        scopes: &[ScopeId],
    ) -> Result<HashMap<ScopeId, LetterSet>> {
        let paths = self.access.paths_in(&mut *conn, scopes).await?;
        let above: BTreeSet<uuid::Uuid> = paths.values().flatten().map(|s| s.id.as_uuid()).collect();
        let rows = sqlx::query(sql(format!(
            "select s.id, s.scope_id, s.version, b.min_percent, b.letter
             from (select distinct on (scope_id) id, scope_id, version from {} where scope_id = any($1)
                   order by scope_id, version desc) s
             join {} b on b.letter_set_id = s.id order by b.min_percent desc",
            self.table("letter_set"),
            self.table("letter_band")
        )))
        .bind(above.into_iter().collect::<Vec<_>>())
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut sets: HashMap<ScopeId, LetterSet> = HashMap::new();
        for row in &rows {
            let scope = ScopeId::from_uuid(row.get("scope_id"));
            sets.entry(scope)
                .or_insert_with(|| LetterSet {
                    id: LetterSetId::from_uuid(row.get("id")),
                    scope,
                    version: row.get("version"),
                    bands: Vec::new(),
                })
                .bands
                .push(Band {
                    min_percent: row.get::<Decimal, _>("min_percent").normalize(),
                    letter: row.get("letter"),
                });
        }
        Ok(paths
            .into_iter()
            .filter_map(|(scope, path)| {
                path.iter()
                    .find_map(|above| sets.get(&above.id))
                    .map(|set| (scope, set.clone()))
            })
            .collect())
    }

    /// The letter set that applies in a scope: the latest version of the nearest scope that has one.
    pub(crate) async fn applicable_letters(&self, scope: ScopeId) -> Result<Option<LetterSet>> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let chain: Vec<uuid::Uuid> = self
            .chain_in(&mut conn, scope)
            .await?
            .iter()
            .map(ScopeId::as_uuid)
            .collect();
        let nearest: Option<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select id from {} where scope_id = any($1) order by array_position($1, scope_id), version desc limit 1",
            self.table("letter_set")
        )))
        .bind(&chain)
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        drop(conn);
        match nearest {
            Some(id) => self.letter_set_by_id(id).await,
            None => Ok(None),
        }
    }

    /// The letter set that applies in a scope.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope, `permission_denied`.
    pub async fn letters_in(&self, actor: &Actor, scope: ScopeId) -> Result<Option<LetterSet>> {
        self.require_definitions(actor, scope).await?;
        self.applicable_letters(scope).await
    }

    /// The letter set that applies in a course.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`.
    pub async fn letters_of_course(&self, actor: &Actor, course: CourseId) -> Result<Option<LetterSet>> {
        let course = self.courses.course(course).await?;
        self.require_view(actor, &course).await?;
        self.applicable_letters(course.scope).await
    }

    /// The letter of a percentage in a course, with the set that applies there; none when no scope has a set
    /// or the percentage is below every band. It is meant for the screens and reports that show grades.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown course.
    pub async fn letter_for_course(&self, course: CourseId, percent: Decimal) -> Result<Option<String>> {
        let course = self.courses.course(course).await?;
        Ok(self
            .applicable_letters(course.scope)
            .await?
            .and_then(|set| letter_for(&set.bands, percent).map(str::to_owned)))
    }
}
