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
// @package   tools/moodle2kampus
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The plugin of traps, converted: every function written whole gives what the plugin gave, with values worked out by
//! hand. Those that stop are listed, with their reasons, in the tests of the converter.

use kampus_common::{Clock, ErrorKind, SystemClock};
use kampus_local_traps::{MODULE, Traps};
use kampus_module::Module;
use uuid::Uuid;

use crate::support::site::{Site, site};

/// The plugin, as a site takes it.
static TRAPS: Module = MODULE;

/// A site with the plugin and one board.
struct Stage {
    /// The site.
    site: Site,
    /// The service of the plugin.
    traps: Traps,
    /// The board.
    board: Uuid,
}

/// A step to put on a board: its label, its weight, whether it is done, and when it was closed and seen, in minutes from
/// now.
type Step<'s> = (&'s str, i64, bool, Option<i32>, Option<i32>);

/// Makes a site with a board that has these steps, put in this order.
async fn stage(steps: &[Step<'_>]) -> (Stage, Vec<Uuid>) {
    let site = site().await.with_plugin(&TRAPS).await;
    let traps: Traps = site.context.service().unwrap();
    let mut stage = Stage {
        site,
        traps,
        board: Uuid::nil(),
    };
    let (board, ids) = stage.board(steps).await;
    stage.board = board;
    (stage, ids)
}

/// Steps with only a label and a weight.
fn plain<'s>(steps: &[(&'s str, i64)]) -> Vec<Step<'s>> {
    steps
        .iter()
        .map(|(label, weight)| (*label, *weight, false, None, None))
        .collect()
}

impl Stage {
    /// A statement of the database over the tables of the plugin.
    fn text(&self, what: &str) -> sqlx::AssertSqlSafe<String> {
        sqlx::AssertSqlSafe(what.replace("{}", &self.site.db.prefix().schema("local_traps")))
    }

    /// Another board, with these steps.
    async fn board(&self, steps: &[Step<'_>]) -> (Uuid, Vec<Uuid>) {
        let board = Uuid::now_v7();
        sqlx::query(self.text("insert into {}.board (id, name) values ($1, 'Board')"))
            .bind(board)
            .execute(self.site.db.pool())
            .await
            .unwrap();
        let mut ids = Vec::new();
        for (label, weight, done, closed, seen) in steps {
            let id = Uuid::now_v7();
            sqlx::query(self.text(
                "insert into {}.step (id, board_id, label, weight, done, closed_at, seen_at) values ($1, $2, $3, $4, \
                 $5, now() + $6 * interval '1 minute', now() + $7 * interval '1 minute')",
            ))
            .bind(id)
            .bind(board)
            .bind(label)
            .bind(weight)
            .bind(done)
            .bind(closed)
            .bind(seen)
            .execute(self.site.db.pool())
            .await
            .unwrap();
            ids.push(id);
        }
        (board, ids)
    }
}

#[tokio::test]
async fn a_loop_keeps_what_each_turn_left() {
    let (s, _) = stage(&plain(&[("A", 1), ("A", 2), ("B", 3), ("A", 4)])).await;
    let (none, _) = s.board(&[]).await;
    assert_eq!(s.traps.total_weight(s.board).await.unwrap(), 1 + 2 + 3 + 4);
    assert_eq!(s.traps.total_weight(none).await.unwrap(), 0);
    assert_eq!(s.traps.last_label(s.board).await.unwrap().as_deref(), Some("A"));
    assert_eq!(s.traps.last_label(none).await.unwrap(), None);
    assert_eq!(s.traps.changes_of_label(s.board).await.unwrap(), 2);
    assert_eq!(s.traps.changes_of_label(none).await.unwrap(), 0);
    assert_eq!(s.traps.joined(s.board).await.unwrap(), "A;A;B;A;");
    assert_eq!(s.traps.joined(none).await.unwrap(), "");
    assert_eq!(s.traps.pairs(s.board).await.unwrap(), 0);
    let (twins, _) = s.board(&plain(&[("A", 5), ("B", 5), ("C", 6)])).await;
    assert_eq!(s.traps.pairs(twins).await.unwrap(), 2);
    s.site.drop().await;
}

#[tokio::test]
async fn a_loop_is_left_where_the_plugin_left_it() {
    let (s, _) = stage(&[
        ("a", 1, true, None, None),
        ("b", 2, false, None, None),
        ("c", 3, false, Some(-5), None),
        ("d", 4, false, None, None),
    ])
    .await;
    let (open, _) = s.board(&plain(&[("x", 1), ("y", 2)])).await;
    let (done, _) = s.board(&[("z", 1, true, None, None)]).await;
    let (none, _) = s.board(&[]).await;
    assert_eq!(s.traps.first_over(s.board, 2).await.unwrap(), "c");
    assert_eq!(s.traps.first_over(s.board, 4).await.unwrap(), "");
    assert_eq!(s.traps.open_before_closed(s.board).await.unwrap(), 1);
    assert_eq!(s.traps.open_before_closed(open).await.unwrap(), 2);
    assert_eq!(s.traps.done_before_pending(s.board).await.unwrap(), "a");
    assert_eq!(s.traps.done_before_pending(open).await.unwrap(), "none");
    assert_eq!(s.traps.done_before_pending(done).await.unwrap(), "none");
    assert_eq!(s.traps.label_where_left(s.board).await.unwrap(), "done");
    assert_eq!(s.traps.label_where_left(open).await.unwrap(), "y");
    assert_eq!(s.traps.label_where_left(none).await.unwrap(), "none");
    s.site.drop().await;
}

#[test]
fn a_name_holds_what_it_was_given_last() {
    assert_eq!([Traps::shadowed(2), Traps::shadowed(5)], [2 * 2 + 2, 5 + 5]);
    let three = [(true, true), (false, true), (false, false)].map(|(a, b)| Traps::one_of_three(a, b));
    assert_eq!(three, [1, 2, 3]);
    assert_eq!([Traps::found_or_not(3), Traps::found_or_not(4)], [-1, 4]);
    let filled = [
        (None, true),
        (None, false),
        (Some(3), true),
        (Some(0), true),
        (Some(0), false),
    ];
    assert_eq!(
        filled.map(|(limit, any)| Traps::filled_inside(limit, any)),
        [7, 1, 3, 0, 0]
    );
    assert_eq!(
        [Traps::given_both(true), Traps::given_both(false)],
        [5 + 10, 1 + 50]
    );
    assert_eq!(Traps::copied_list(7), 7 + 50);
}

#[tokio::test]
async fn what_is_not_given_is_what_the_plugin_said() {
    let (s, _) = stage(&plain(&[("a", 3), ("b", 10), ("c", 11), ("d", 40)])).await;
    assert_eq!(s.traps.heavier_than(s.board, 3).await.unwrap(), 3);
    assert_eq!(s.traps.heavy(s.board).await.unwrap(), 2);
    s.site.drop().await;
}

#[tokio::test]
async fn a_row_that_is_not_there_is_told_apart_from_an_empty_one() {
    let (s, steps) = stage(&plain(&[("one", 1), ("", 2)])).await;
    let nobody = Uuid::now_v7();
    assert_eq!(s.traps.missing_step(steps[0]).await.unwrap(), "one");
    assert_eq!(s.traps.missing_step(steps[1]).await.unwrap(), "");
    assert_eq!(s.traps.missing_step(nobody).await.unwrap(), "missing");
    assert_eq!(s.traps.missing_label(steps[0]).await.unwrap(), "label one");
    assert_eq!(s.traps.missing_label(steps[1]).await.unwrap(), "label ");
    assert_eq!(s.traps.missing_label(nobody).await.unwrap(), "missing");
    let refused = s.traps.is_empty(nobody).await.unwrap_err();
    assert_eq!(
        (refused.kind(), refused.code()),
        (ErrorKind::NotFound, "local_traps.step_missing")
    );
    s.site.drop().await;
}

#[tokio::test]
async fn zero_and_nothing_are_told_apart() {
    let (s, steps) = stage(&[
        ("neither", 0, false, None, None),
        ("closed", 0, false, Some(-9), None),
        ("seen", 0, false, None, Some(-9)),
        ("later", 0, false, Some(9), Some(9)),
    ])
    .await;
    let (mut empty, mut unseen, mut either) = (vec![], vec![], vec![]);
    for step in &steps {
        empty.push(s.traps.is_empty(*step).await.unwrap());
        unseen.push(s.traps.is_unseen(*step).await.unwrap());
        either.push(s.traps.closed_or_seen(*step).await.unwrap());
    }
    assert_eq!(empty, [true, false, true, false]);
    assert_eq!(unseen, [true, true, false, false]);
    assert_eq!(either, [false, true, false, true]);
    let limits = [None, Some(0), Some(3)].map(Traps::kind_of_limit);
    assert_eq!(limits, ["none", "zero", "some"]);
    assert_eq!(Traps::least(), 3);
    assert_eq!(Traps::permission(), "local_traps.see");
    assert_eq!(Traps::kind_of_next(None), "all");
    assert_eq!(Traps::kind_of_next(Some(steps[0])), "one");
    assert_eq!(s.traps.open_count(s.board, SystemClock.now()).await.unwrap(), 3);
    assert_eq!(s.traps.without_next(s.board).await.unwrap(), 4);
    sqlx::query(s.text("update {}.step set next_id = $1 where id = $2"))
        .bind(steps[1])
        .bind(steps[0])
        .execute(s.site.db.pool())
        .await
        .unwrap();
    assert_eq!(s.traps.without_next(s.board).await.unwrap(), 3);
    s.site.drop().await;
}

#[tokio::test]
async fn what_the_function_asks_of_what_it_is_given_is_still_asked() {
    let (s, steps) = stage(&plain(&[("a", 1), ("b", 2)])).await;
    s.board(&plain(&[("c", 3)])).await;
    assert_eq!(s.traps.count_for(Some(s.board)).await.unwrap(), 2);
    assert_eq!(s.traps.count_for(None).await.unwrap(), 3);
    assert_eq!(s.traps.count_unless(Some(s.board)).await.unwrap(), 2);
    assert_eq!(s.traps.count_unless(None).await.unwrap(), -1);
    assert_eq!(s.traps.count_none().await.unwrap(), -1);
    sqlx::query(s.text("update {}.step set mode = 2 where id = $1"))
        .bind(steps[0])
        .execute(s.site.db.pool())
        .await
        .unwrap();
    let (last, first) = (steps[0], steps[1]);
    assert_eq!(
        [
            s.traps.mode_of(last).await.unwrap(),
            s.traps.mode_of(first).await.unwrap()
        ],
        [2, 0]
    );
    assert!(s.traps.is_last_mode(last).await.unwrap());
    assert!(!s.traps.is_last_mode(first).await.unwrap());
    s.site.drop().await;
}

#[tokio::test]
async fn an_identifier_that_may_be_none_is_asked_as_none() {
    let (s, steps) = stage(&plain(&[("a", 1), ("b", 2), ("c", 3)])).await;
    sqlx::query(s.text("update {}.step set next_id = $1 where id = $2"))
        .bind(steps[1])
        .bind(steps[0])
        .execute(s.site.db.pool())
        .await
        .unwrap();
    for (next, times) in [(Some(steps[1]), 1), (Some(steps[2]), 0), (None, 2)] {
        assert_eq!(s.traps.followed_by(s.board, next).await.unwrap(), times);
        assert_eq!(s.traps.followed_too(s.board, next).await.unwrap(), times);
    }
    assert!(s.traps.is_before(steps[0], Some(steps[1])).await.unwrap());
    assert!(!s.traps.is_before(steps[0], None).await.unwrap());
    assert!(s.traps.is_before(steps[1], None).await.unwrap());
    s.site.drop().await;
}

#[test]
fn what_no_other_class_changes_is_called() {
    assert_eq!((Traps::holds(), Traps::holds_more()), (3, 4));
    assert_eq!(Traps::own_room(), 5);
    assert_eq!(Traps::told(2), 3);
}

#[tokio::test]
async fn rows_come_in_the_order_the_plugin_had() {
    let (s, _) = stage(&[
        ("a", 9, false, Some(20), None),
        ("b", 5, false, None, None),
        ("c", 1, false, Some(10), None),
    ])
    .await;
    let (none, _) = s.board(&[]).await;
    assert_eq!(s.traps.first_label(s.board).await.unwrap(), "a");
    assert_eq!(s.traps.first_label(none).await.unwrap(), "none");
    assert_eq!(s.traps.by_closing(s.board).await.unwrap(), "bca");
    assert_eq!(s.traps.by_closing_down(s.board).await.unwrap(), "acb");
    let (one, _) = s.board(&plain(&[("only", 1)])).await;
    assert_eq!(s.traps.only_step(one).await.unwrap(), "only");
    let several = s.traps.only_step(s.board).await.unwrap_err();
    assert_eq!(
        (several.kind(), several.code()),
        (ErrorKind::Conflict, "local_traps.several_rows")
    );
    let missing = s.traps.only_step(none).await.unwrap_err();
    assert_eq!(
        (missing.kind(), missing.code()),
        (ErrorKind::NotFound, "local_traps.step_missing")
    );
    s.site.drop().await;
}

#[tokio::test]
async fn what_is_written_is_what_the_plugin_wrote() {
    let (s, _) = stage(&plain(&[("a", 1), ("b", 2)])).await;
    let (other, _) = s.board(&plain(&[("x", 7)])).await;
    s.traps.heavier(s.board).await.unwrap();
    assert_eq!(s.traps.total_weight(s.board).await.unwrap(), 2 + 3);
    assert_eq!(s.traps.total_weight(other).await.unwrap(), 7);
    s.traps.copy_steps(s.board, other).await.unwrap();
    assert_eq!(s.traps.joined(other).await.unwrap(), "a;b;x;");
    assert_eq!(s.traps.total_weight(other).await.unwrap(), 2 + 3 + 7);
    assert_eq!(s.traps.joined(s.board).await.unwrap(), "a;b;");
    assert_eq!(s.traps.before_adding(other).await.unwrap(), 3);
    assert_eq!(s.traps.before_adding(other).await.unwrap(), 4);
    s.site.drop().await;
}

#[test]
fn a_text_counts_as_it_counted() {
    let labels = ["", "0", "00", " ", "a"];
    assert_eq!(labels.map(Traps::counts), [false, false, true, true, true]);
    assert_eq!(labels.map(Traps::or_none), ["none", "none", "00", " ", "a"]);
    assert_eq!(
        labels.map(Traps::is_empty_text),
        [true, false, false, false, false]
    );
    assert_eq!(["open", "Open", ""].map(Traps::is_open), [true, false, false]);
    assert_eq!(["10", "10.0", "010"].map(Traps::is_ten), [true, false, false]);
}

#[test]
fn texts_and_numbers_are_worked_out_as_they_were() {
    assert_eq!([7, -7, 6].map(Traps::rest), [1, -1, 0]);
    assert_eq!(
        [" \t a b \n", "\u{a0}a", "\0a\u{b}"].map(Traps::clean),
        ["a b", "\u{a0}a", "a"]
    );
    assert_eq!(Traps::shown("a < b"), "a < b");
    assert_eq!(Traps::small("\u{c1}BC"), "\u{c1}bc");
    assert_eq!(["", "a", "a,,b"].map(Traps::parts), [1, 1, 3]);
    assert_eq!(
        [1, 2, 3, 0].map(Traps::size_name),
        ["small", "small", "medium", "large"]
    );
}
