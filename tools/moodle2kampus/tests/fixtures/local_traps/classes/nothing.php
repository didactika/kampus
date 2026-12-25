<?php
// Traps is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Traps is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * Nothing, no, zero, an empty text and a row that is missing.
 *
 * @package    local_traps
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

namespace local_traps;

/**
 * Nothing, no, zero, an empty text and a row that is missing.
 */
class nothing {
    /**
     * A row that may be missing.
     *
     * @param int $stepid What it looks at.
     * @return string
     */
    public static function missing_step(int $stepid): string {
        global $DB;
        $step = $DB->get_record('local_traps_step', ['id' => $stepid]);
        if (!$step) {
            return 'missing';
        }
        return $step->label;
    }

    /**
     * A value of a row that may be missing, which is no then.
     *
     * @param int $stepid What it looks at.
     * @return string
     */
    public static function missing_label(int $stepid): string {
        global $DB;
        $label = $DB->get_field('local_traps_step', 'label', ['id' => $stepid]);
        if ($label === false) {
            return 'missing';
        }
        return 'label ' . $label;
    }

    /**
     * Whether a date that is zero when there is none is set, which it always is.
     *
     * @param int $stepid What it looks at.
     * @return bool
     */
    public static function is_set(int $stepid): bool {
        global $DB;
        $step = $DB->get_record('local_traps_step', ['id' => $stepid], '*', MUST_EXIST);
        return isset($step->timeclosed);
    }

    /**
     * Whether a date that is zero when there is none is empty.
     *
     * @param int $stepid What it looks at.
     * @return bool
     */
    public static function is_empty(int $stepid): bool {
        global $DB;
        $step = $DB->get_record('local_traps_step', ['id' => $stepid], '*', MUST_EXIST);
        return empty($step->timeclosed);
    }

    /**
     * Whether a date that is nothing when there is none is nothing.
     *
     * @param int $stepid What it looks at.
     * @return bool
     */
    public static function is_unseen(int $stepid): bool {
        global $DB;
        $step = $DB->get_record('local_traps_step', ['id' => $stepid], '*', MUST_EXIST);
        return is_null($step->timeseen);
    }

    /**
     * The first of two dates that is there, where zero is there.
     *
     * @param int $stepid What it looks at.
     * @return bool
     */
    public static function closed_or_seen(int $stepid): bool {
        global $DB;
        $step = $DB->get_record('local_traps_step', ['id' => $stepid], '*', MUST_EXIST);
        $when = $step->timeclosed ?? $step->timeseen;
        return !empty($when);
    }

    /**
     * Nothing is not the same as zero.
     *
     * @param int|null $limit What it looks at.
     * @return string
     */
    public static function kind_of_limit(?int $limit = null): string {
        if ($limit === null) {
            return 'none';
        }
        if ($limit == 0) {
            return 'zero';
        }
        return 'some';
    }

    /**
     * Whether a step is given, nothing being that all are.
     *
     * @param int|null $nextid What it looks at.
     * @return string
     */
    public static function kind_of_next(?int $nextid = null): string {
        if ($nextid === null) {
            return 'all';
        }
        return 'one';
    }

    /**
     * Gives a zero where nothing was looked for.
     *
     * @param int $stepid What it looks at.
     * @return string
     */
    public static function next_of(int $stepid): string {
        global $DB;
        $step = $DB->get_record('local_traps_step', ['id' => $stepid], '*', MUST_EXIST);
        return self::kind_of_next($step->nextid);
    }

    /**
     * A number of a table against nothing.
     *
     * @param int $stepid What it looks at.
     * @return bool
     */
    public static function weighs_nothing(int $stepid): bool {
        global $DB;
        $step = $DB->get_record('local_traps_step', ['id' => $stepid], '*', MUST_EXIST);
        return $step->weight == null;
    }

    /**
     * A number of a table against zero and its type.
     *
     * @param int $stepid What it looks at.
     * @return bool
     */
    public static function weighs_zero(int $stepid): bool {
        global $DB;
        $step = $DB->get_record('local_traps_step', ['id' => $stepid], '*', MUST_EXIST);
        return $step->weight === 0;
    }

    /**
     * How many steps of a board were not closed before a moment: zero is before.
     *
     * @param int $boardid What it looks at.
     * @param int $now What it looks at.
     * @return int
     */
    public static function open_count(int $boardid, int $now): int {
        global $DB;
        return $DB->count_records_select('local_traps_step', 'boardid = :board AND timeclosed < :now',
            ['board' => $boardid, 'now' => $now]);
    }

    /**
     * How many steps of a board have none after them.
     *
     * @param int $boardid What it looks at.
     * @return int
     */
    public static function without_next(int $boardid): int {
        global $DB;
        return $DB->count_records('local_traps_step', ['boardid' => $boardid, 'nextid' => 0]);
    }

    /**
     * How many steps have nothing where they have a zero.
     *
     * @param int $boardid What it looks at.
     * @return int
     */
    public static function next_is_nothing(int $boardid): int {
        global $DB;
        return $DB->count_records('local_traps_step', ['boardid' => $boardid, 'nextid' => null]);
    }

    /**
     * How many steps a board has, or all of them for no board.
     */
    public static function count_for(int $boardid): int {
        global $DB;
        if (empty($boardid)) {
            return $DB->count_records('local_traps_step');
        }
        return $DB->count_records('local_traps_step', ['boardid' => $boardid]);
    }

    /**
     * The same, where no board is something else.
     */
    public static function count_unless($boardid = false): int {
        global $DB;
        if ($boardid === false) {
            return -1;
        }
        return $DB->count_records('local_traps_step', ['boardid' => $boardid]);
    }

    /**
     * Asks for no board.
     */
    public static function count_none(): int {
        return self::count_unless();
    }

    /**
     * How a step is done, which is one of several ways.
     */
    public static function mode_of(int $stepid): int {
        global $DB;
        $step = $DB->get_record('local_traps_step', ['id' => $stepid], '*', MUST_EXIST);
        return $step->mode;
    }

    /**
     * Whether a step is done the last way.
     */
    public static function is_last_mode(int $stepid): bool {
        global $DB;
        $step = $DB->get_record('local_traps_step', ['id' => $stepid], '*', MUST_EXIST);
        return $step->mode == 2;
    }

    /**
     * Gives a value to what somebody did not fill, in what a form gives and not in a row.
     *
     * @param stdClass $step What a form gives.
     */
    public static function filled_in($step) {
        if (!isset($step->label)) {
            $step->label = 'none';
        }
    }

    /**
     * No, where the type makes it an empty text.
     */
    public static function no_label(): ?string {
        return false;
    }

    /**
     * What a page says while it is asked for, which is not so in the rest.
     */
    public static function is_alone(): string {
        if (!TRAPS_ALONE) {
            return 'with others';
        }
        return 'alone';
    }

    /**
     * A constant that depends on something.
     */
    public static function most(): int {
        return TRAPS_MOST;
    }

    /**
     * One that has its value whatever happens.
     */
    public static function least(): int {
        return TRAPS_LEAST;
    }

    /**
     * The name of a table, which is another one now.
     */
    public static function table(): string {
        return 'local_traps_step';
    }

    /**
     * The names of some permissions.
     */
    public static function permissions(): array {
        return ['moodle/course:view', 'local/traps:see'];
    }

    /**
     * The name of a class.
     */
    public static function event_name(): string {
        return '\\local_traps\\event\\step_done';
    }

    /**
     * The name of a permission of the plugin, which has a new one.
     */
    public static function permission(): string {
        return 'local/traps:see';
    }

    /**
     * How many steps of a board have one after them, or none for zero.
     */
    public static function followed_by(int $boardid, int $nextid): int {
        global $DB;
        return $DB->count_records('local_traps_step', ['boardid' => $boardid, 'nextid' => $nextid]);
    }

    /**
     * The same, for whoever asks this one.
     */
    public static function followed_too(int $boardid, int $nextid): int {
        return self::followed_by($boardid, $nextid);
    }

    /**
     * The same, where it is not known whether none is zero.
     *
     * @param int $boardid What it looks at.
     * @param int $nextid What it looks at.
     */
    public static function followed_by_any($boardid, $nextid): int {
        global $DB;
        return $DB->count_records('local_traps_step', ['boardid' => $boardid, 'nextid' => $nextid]);
    }

    /**
     * The same with a condition written as text.
     */
    public static function followed_where(int $boardid, int $nextid): int {
        global $DB;
        return $DB->count_records_select('local_traps_step', 'boardid = ? AND nextid = ?', [$boardid, $nextid]);
    }

    /**
     * Whether a step has one after it, or none for zero.
     */
    public static function is_before(int $stepid, int $nextid): bool {
        global $DB;
        $step = $DB->get_record('local_traps_step', ['id' => $stepid], '*', MUST_EXIST);
        return $step->nextid == $nextid;
    }

    /**
     * What something has when nobody says it: a text, no, and nothing for what is not known.
     */
    public static function default_of(string $key) {
        switch ($key) {
            case 'label':
                return 'none';
            case 'done':
                return false;
        }
    }

    /**
     * A row where the type says a list.
     */
    public static function as_list(int $stepid): array {
        global $DB;
        return $DB->get_record('local_traps_step', ['id' => $stepid]);
    }

    /**
     * One more, told to whoever looks at the console.
     */
    public static function told(int $weight): int {
        mtrace('One more than ' . $weight);
        return $weight + 1;
    }

    /**
     * The column the steps are put in order by.
     */
    public static function get_sort_field(): string {
        return 'weight';
    }

    /**
     * The address of a page of the plugin.
     */
    public static function page_of_steps(): string {
        return '/local/traps/view.php';
    }

    /**
     * The name of a picture of the plugin.
     */
    public static function picture(): string {
        return 'local_traps/step';
    }

    /**
     * A name put together with that of the plugin.
     */
    public static function name_of(string $what): string {
        return 'local_traps_' . $what;
    }
}
