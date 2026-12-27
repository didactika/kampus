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

//! The functions of a plugin: what is written, what is not and why.

use moodle2kampus::model::{LogicState, Model, Piece};
use moodle2kampus::write;

use super::support::{model, tables};

/// The boxes of the plugin of these tests.
const BOX: &str = r#"<FIELDS>
    <FIELD NAME="id" TYPE="int" LENGTH="10" NOTNULL="true" SEQUENCE="true"/>
    <FIELD NAME="courseid" TYPE="int" LENGTH="10" NOTNULL="true"/>
    <FIELD NAME="name" TYPE="char" LENGTH="100" NOTNULL="true"/>
    <FIELD NAME="weight" TYPE="int" LENGTH="10" NOTNULL="true" DEFAULT="0"/>
    <FIELD NAME="timeclosed" TYPE="int" LENGTH="10" NOTNULL="true" DEFAULT="0"/>
</FIELDS><KEYS><KEY NAME="courseid" TYPE="foreign" FIELDS="courseid" REFTABLE="course" REFFIELDS="id"/></KEYS>"#;

/// The permission of the plugin of these tests.
const ACCESS: &str = "<?php $capabilities = ['local/sample:manage' => ['captype' => 'write', 'contextlevel' => \
                      CONTEXT_COURSE, 'archetypes' => ['manager' => CAP_ALLOW]]];";

/// A plugin with the functions a test gives.
fn plugin(functions: &str) -> Model {
    let xml = tables(&[("local_sample_box", BOX)]);
    let library = format!("<?php\n{functions}");
    model(&[
        ("db/install.xml", &xml),
        ("db/access.php", ACCESS),
        ("locallib.php", &library),
    ])
}

/// A function of a plugin, by its name now.
fn piece<'m>(model: &'m Model, name: &str) -> &'m Piece {
    let named: Vec<&str> = model.pieces.iter().map(|p| p.name.as_str()).collect();
    model
        .pieces
        .iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("{name} is not one of {named:?}"))
}

/// Its code in one line.
fn code(piece: &Piece) -> String {
    piece.logic.code.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn a_function_is_written_whole_with_its_types() {
    let model = plugin(
        "/**
         * Whether a box is closed.
         *
         * @param int $boxid The box.
         * @param int $now The moment.
         * @return bool
         */
        function local_sample_is_closed($boxid, $now) {
            global $DB;
            $box = $DB->get_record('local_sample_box', ['id' => $boxid], '*', MUST_EXIST);
            $unused = 3;
            return $box->timeclosed && $box->timeclosed <= $now;
        }",
    );
    let logic = &piece(&model, "is_closed").logic;
    assert_eq!(logic.state, LogicState::Written, "{}", logic.why);
    let takes: Vec<(&str, &str)> = logic
        .takes
        .iter()
        .map(|t| (t.name.as_str(), t.ty.as_str()))
        .collect();
    assert_eq!(takes, [("box_id", "Uuid"), ("now", "Timestamp")]);
    assert_eq!(logic.answers, "bool");
    let code = code(piece(&model, "is_closed"));
    assert!(code.contains("where id = $1"), "{code}");
    assert!(code.contains("local_sample.box_value_missing"), "{code}");
    assert!(!code.contains("unused"), "{code}");
}

#[test]
fn changes_that_go_together_go_in_one_transaction() {
    let model = plugin(
        "function local_sample_double(int $courseid): void {
            global $DB;
            foreach ($DB->get_records('local_sample_box', ['courseid' => $courseid]) as $box) {
                $DB->set_field('local_sample_box', 'weight', $box->weight * 2, ['id' => $box->id]);
            }
        }
        function local_sample_rename(int $boxid, string $name): void {
            global $DB;
            $DB->set_field('local_sample_box', 'name', $name, ['id' => $boxid]);
        }",
    );
    let double = piece(&model, "double");
    assert_eq!(double.logic.state, LogicState::Written, "{}", double.logic.why);
    let code_of_double = code(double);
    assert_eq!(
        code_of_double.matches("self.db.begin()").count(),
        1,
        "{code_of_double}"
    );
    assert_eq!(
        code_of_double.matches("tx.commit()").count(),
        1,
        "{code_of_double}"
    );
    let rename = piece(&model, "rename");
    assert_eq!(rename.logic.state, LogicState::Written, "{}", rename.logic.why);
    assert!(!code(rename).contains("begin()"));
}

#[test]
fn a_text_is_empty_and_a_list_says_of_what_it_is() {
    let model = plugin(
        "/**
         * Rooms in one line.
         *
         * @param string[] $rooms The rooms.
         * @param string $before What goes before.
         * @return string
         */
        function local_sample_line(array $rooms, string $before): string {
            if ($before === '') {
                return implode(', ', $rooms);
            }
            return $before . implode(', ', $rooms);
        }",
    );
    let line = piece(&model, "line");
    assert_eq!(line.logic.state, LogicState::Written, "{}", line.logic.why);
    assert_eq!(line.logic.takes[0].ty, "&[String]");
    assert!(code(line).starts_with("if before.is_empty() {"), "{}", code(line));
}

#[test]
fn what_is_worked_out_stays_in_its_range() {
    let model = plugin(
        "function local_sample_work(int $many): int {
            return 2 * $many + 3 * 4 - (10 - $many);
        }
        function local_sample_opposite(int $many): int {
            return -$many;
        }
        function local_sample_term(int $timefrom, int $days): int {
            return $timefrom - $days * DAYSECS;
        }",
    );
    assert_eq!(
        code(piece(&model, "work")),
        "many.saturating_mul(2).saturating_add(12).saturating_sub(10_i64.saturating_sub(many))"
    );
    assert_eq!(code(piece(&model, "opposite")), "many.saturating_neg()");
    let term = code(piece(&model, "term"));
    assert!(term.contains("days.saturating_mul(86_400)"), "{term}");
    for operator in [" * ", " + ", " - "] {
        assert!(!term.contains(operator), "{term}");
    }
}

#[test]
fn what_may_not_be_there_has_to_be_looked_at() {
    let model = plugin(
        "function local_sample_name(int $boxid): string {
            global $DB;
            $box = $DB->get_record('local_sample_box', ['id' => $boxid]);
            return $box->name;
        }
        function local_sample_name_or_nothing(int $boxid): string {
            global $DB;
            $box = $DB->get_record('local_sample_box', ['id' => $boxid]);
            if (!$box) {
                return '';
            }
            return $box->name;
        }",
    );
    let logic = &piece(&model, "name").logic;
    assert_ne!(logic.state, LogicState::Written);
    assert_eq!(logic.why, "it reads `name` of something that may not be there");
    let sure = &piece(&model, "name_or_nothing").logic;
    assert_eq!(sure.state, LogicState::Written, "{}", sure.why);
}

#[test]
fn a_function_that_stops_changes_nothing_and_keeps_its_permission() {
    let model = plugin(
        "function local_sample_empty(int $courseid): void {
            global $DB, $PAGE;
            require_capability('local/sample:manage', context_course::instance($courseid));
            $DB->delete_records('local_sample_box', ['courseid' => $courseid]);
            an_unknown_thing($courseid);
        }",
    );
    let empty = piece(&model, "empty");
    assert_eq!(empty.logic.state, LogicState::Partly);
    assert_eq!(empty.logic.why, "it uses `an_unknown_thing` of the platform");
    assert_eq!(empty.logic.line, Some(6));
    let code = code(empty);
    assert!(
        code.contains("self.require(actor, crate::permissions::MANAGE"),
        "{code}"
    );
    assert!(!code.contains("delete from"), "{code}");
    assert!(code.ends_with("waiting(\"local_sample_empty\").await"), "{code}");
    assert_eq!(empty.logic.left[0], "Takes rows out of `box_value`");
    assert!(empty.logic.left[1].contains("an_unknown_thing"));
}

#[test]
fn a_function_calls_another_one_of_the_plugin() {
    let model = plugin(
        "function local_sample_heavy(int $boxid): bool {
            return local_sample_weight($boxid) > 100;
        }
        function local_sample_weight(int $boxid): int {
            global $DB;
            return $DB->get_field('local_sample_box', 'weight', ['id' => $boxid], MUST_EXIST);
        }
        function local_sample_round(int $boxid): int {
            return local_sample_round($boxid);
        }",
    );
    let heavy = piece(&model, "heavy");
    assert_eq!(heavy.logic.state, LogicState::Written, "{}", heavy.logic.why);
    assert_eq!(code(heavy), "Ok(self.weight(box_id).await? > 100)");
    let round = &piece(&model, "round").logic;
    assert_eq!(round.state, LogicState::Waiting);
    assert_eq!(round.why, "it calls itself, or another function that calls it");
}

#[test]
fn a_statement_written_by_hand_waits_and_says_over_what() {
    let model = plugin(
        "function local_sample_count(int $courseid) {
            global $DB;
            return $DB->count_records_sql('SELECT COUNT(1) FROM {local_sample_box} WHERE courseid = ?', [$courseid]);
        }",
    );
    let logic = &piece(&model, "count").logic;
    assert_eq!(logic.state, LogicState::Waiting);
    assert_eq!(logic.why, "it asks the database with a statement of its own");
    assert_eq!(
        logic.left[0],
        "Asks the database with a statement over `box_value`"
    );
}

#[test]
fn a_parameter_named_as_a_word_of_the_language_has_another_name() {
    let model = plugin(
        "function local_sample_is_wide(string $type, int $match): bool {
            return $type === 'wide' && $match > 1;
        }",
    );
    let logic = &piece(&model, "is_wide").logic;
    assert_eq!(logic.state, LogicState::Written, "{}", logic.why);
    let names: Vec<&str> = logic.takes.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["type_value", "match_value"]);
    assert!(write::write(&model, &write::Options::default()).is_ok());
}

#[test]
fn a_function_that_is_declared_and_is_not_there_waits_with_its_signature() {
    let model = model(&[(
        "db/services.php",
        "<?php $functions = ['local_sample_find' => ['classname' => 'local_sample\\external',
            'methodname' => 'find', 'description' => 'Finds.', 'type' => 'read']];",
    )]);
    let logic = &piece(&model, "find").logic;
    assert_eq!(logic.state, LogicState::Waiting);
    assert_eq!(logic.why, "the plugin names it and has no such function");
    assert!(logic.receiver && logic.actor && logic.fails && !logic.answers.is_empty());
    assert!(write::write(&model, &write::Options::default()).is_ok());
}

#[test]
fn a_method_that_other_classes_have_too_is_not_taken_for_that_of_its_own() {
    let model = model(&[
        (
            "classes/shape.php",
            "<?php namespace local_sample;
            abstract class shape {
                abstract public function sides(): int;
                public function colour(): string { return 'red'; }
                public function round(): bool { return $this->sides() == 0; }
                public function says(): string { return $this->colour(); }
                public static function wide(): int { return 3; }
                public static function half(): int { return static::wide() - 1; }
                public static function more(): int { return self::wide() + 1; }
            }",
        ),
        (
            "classes/ring.php",
            "<?php namespace local_sample;
            class ring extends shape {
                public function sides(): int { return 0; }
                public function colour(): string { return 'gold'; }
                public static function wide(): int { return 9; }
            }",
        ),
    ]);
    let why = |name: &str| {
        let logic = &piece(&model, name).logic;
        assert_ne!(logic.state, LogicState::Written, "{name}: {}", logic.code);
        logic.why.clone()
    };
    assert_eq!(
        why("round"),
        "which `sides` runs depends on the class of the object"
    );
    assert_eq!(
        why("says"),
        "which `colour` runs depends on the class of the object"
    );
    assert_eq!(
        why("half"),
        "which `wide` runs depends on the class of the object"
    );
    assert_eq!(piece(&model, "more").logic.state, LogicState::Written);
}

#[test]
fn a_text_that_is_part_of_a_statement_is_not_kept() {
    let model = plugin(
        "function local_sample_join(bool $all): string {
            $what = $all ? '*' : 'b.name';
            return $what . ' FROM {local_sample_box} b';
        }
        function local_sample_order(): string {
            return 'ORDER BY weight';
        }
        function local_sample_hint(): string {
            return 'Select one from the list';
        }",
    );
    for name in ["join", "order"] {
        let logic = &piece(&model, name).logic;
        assert_ne!(logic.state, LogicState::Written, "{name}: {}", logic.code);
        assert_eq!(logic.why, "it puts together a statement of the database");
    }
    assert_eq!(piece(&model, "hint").logic.state, LogicState::Written);
}

#[test]
fn an_error_with_a_sentence_has_its_first_words_as_its_code() {
    let model = plugin(
        "function local_sample_weigh(int $weight): void {
            if ($weight > 9) {
                throw new \\coding_exception('Too heavy: ' . $weight);
            }
            if ($weight < 0) {
                throw new \\moodle_exception(\"The weight {$weight} is not one\");
            }
            throw new \\coding_exception($weight);
        }",
    );
    let found = code(piece(&model, "weigh"));
    for expected in [
        r#"Error::internal("local_sample.too_heavy")"#,
        r#"Error::conflict("local_sample.the_weight")"#,
        r#"Error::internal("local_sample.coding")"#,
    ] {
        assert!(found.contains(expected), "{expected} in {found}");
    }
}

#[test]
fn what_is_begun_names_only_what_says_what_it_is() {
    let model = plugin(
        "/**
         * Tells what a note says.
         *
         * @param string $value The note.
         * @param bool $closed Whether it is closed.
         * @return string
         */
        function local_sample_note(string $value, bool $closed): string {
            $warnings = [];
            if ($closed) {
                throw new moodle_exception('closed', 'local_sample');
            }
            $first = trim($value);
            if ($first === '') {
                $note = null;
            } else {
                $note = $first;
            }
            return unknown_to_everybody($note, $warnings, $first);
        }",
    );
    let note = piece(&model, "note");
    assert_eq!(note.logic.state, LogicState::Partly, "{}", note.logic.why);
    let code = code(note);
    assert!(!code.contains("Vec::new()"), "{code}");
    assert!(!code.contains("= None;"), "{code}");
    assert!(
        code.contains("let first = ") && code.contains("let note = if"),
        "{code}"
    );
}

#[test]
fn what_is_written_has_the_form_whoever_reads_it_expects() {
    let model = plugin(
        "/**
         * The colours of the boxes.
         *
         * @return string[]
         */
        function local_sample_colours() {
            $colours = [];
            $colours[] = 'red';
            $colours[] = 'green';
            return $colours;
        }
        /**
         * Whether a weight is of one of the closed kinds.
         *
         * @param int $weight The weight.
         * @return bool
         */
        function local_sample_is_kind(int $weight): bool {
            $kinds = [1, 2, 3];
            return in_array($weight, $kinds);
        }
        /**
         * Whether a weight is taken.
         *
         * @param int $weight The weight.
         * @return bool
         */
        function local_sample_is_taken(int $weight): bool {
            if ($weight > 10) {
                return false;
            } else if ($weight < 0) {
                return false;
            }
            return true;
        }
        /**
         * The weight that counts.
         *
         * @param int $weight The weight.
         * @return int
         */
        function local_sample_counts(int $weight): int {
            if ($weight < 0) {
                $weight = 0;
            }
            if ($weight > 16) {
                $weight = 16;
            }
            return $weight;
        }
        /**
         * Whether a box is open at a moment.
         *
         * @param int $boxid The box.
         * @param int $now The moment.
         * @return bool
         */
        function local_sample_is_open(int $boxid, int $now): bool {
            global $DB;
            $box = $DB->get_record('local_sample_box', ['id' => $boxid], '*', MUST_EXIST);
            if (!$box->timeclosed) {
                return false;
            } else if ($box->timeclosed > $now) {
                return false;
            }
            return true;
        }",
    );
    let written = |name: &str| {
        let piece = piece(&model, name);
        assert_eq!(piece.logic.state, LogicState::Written, "{}", piece.logic.why);
        code(piece)
    };
    let colours = written("colours");
    assert_eq!(colours, "vec![\"red\".to_owned(), \"green\".to_owned()]");
    let kind = written("is_kind");
    assert!(kind.contains("[1, 2, 3]") && !kind.contains("vec!"), "{kind}");
    let taken = written("is_taken");
    assert_eq!(taken, "weight <= 10 && weight >= 0");
    let open = written("is_open");
    assert!(!open.contains("if "), "{open}");
    let holds = "Ok(box_value.closed_at.is_some() && box_value.closed_at <= Some(now))";
    assert!(open.ends_with(holds), "{open}");
    let counts = written("counts");
    assert!(counts.contains("weight.clamp(0, 16)"), "{counts}");
}

#[test]
fn what_a_setting_says_is_given_as_it_is_read() {
    let settings = "<?php
        if ($hassiteconfig) {
            $settings = new admin_settingpage('local_sample', new lang_string('pluginname', 'local_sample'));
            $settings->add(new admin_setting_configcheckbox('local_sample/closed', 'Closed', '', 1));
            $settings->add(new admin_setting_configcheckbox('local_sample/heavy', 'Heavy', '', 1));
        }";
    let library = "<?php
        /**
         * Whether a box of a weight is taken.
         *
         * @param int $weight The weight.
         * @return bool
         */
        function local_sample_is_taken(int $weight): bool {
            if ($weight > 10) {
                return get_config('local_sample', 'heavy');
            }
            return get_config('local_sample', 'closed');
        }";
    let model = model(&[("settings.php", settings), ("locallib.php", library)]);
    let taken = piece(&model, "is_taken");
    assert_eq!(taken.logic.state, LogicState::Written, "{}", taken.logic.why);
    let code = code(taken);
    assert_eq!(code.matches("setting_on(").count(), 2, "{code}");
    assert!(!code.contains("Ok("), "{code}");
}

#[test]
fn what_stops_says_which_values_nobody_reads() {
    let model = plugin(
        "/**
         * Something of a box.
         *
         * @param int $weight The weight.
         * @return mixed
         */
        function local_sample_stops(int $weight) {
            if ($weight == 0) {
                $weight = 5;
            }
            return local_other_thing($weight);
        }",
    );
    let stops = piece(&model, "stops");
    assert_eq!(stops.logic.state, LogicState::Partly, "{}", stops.logic.why);
    let code = code(stops);
    assert!(code.contains("let _ = &weight;"), "{code}");
}

#[test]
fn a_name_of_the_code_goes_between_marks_in_the_documentation() {
    let model = plugin(
        "/**
         * Watches \\local_sample\\event\\box_closed events (APCu) before die().
         *
         * @return bool
         */
        function local_sample_watches() {
            return true;
        }",
    );
    let written = write::write(&model, &write::Options::default()).unwrap();
    let service = written.plugin.get("src/service/library.rs").unwrap();
    let said = "/// Watches `local_sample\\event\\box_closed` events (`APCu`) before `die()`.";
    assert!(service.contains(said), "{service}");
}
