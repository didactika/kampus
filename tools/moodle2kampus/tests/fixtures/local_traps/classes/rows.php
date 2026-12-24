<?php
// Traps is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Traps is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * Rows: their order, their changes and who else holds them.
 *
 * @package    local_traps
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

namespace local_traps;

/**
 * Rows: their order, their changes and who else holds them.
 */
class rows {
    /**
     * The first of some rows nobody put in order.
     *
     * @param int $boardid What it looks at.
     * @return string
     */
    public static function first_label(int $boardid): string {
        global $DB;
        $steps = $DB->get_records('local_traps_step', ['boardid' => $boardid]);
        $first = reset($steps);
        if (!$first) {
            return 'none';
        }
        return $first->label;
    }

    /**
     * The labels in the order they were closed, those that were not first.
     *
     * @param int $boardid What it looks at.
     * @return string
     */
    public static function by_closing(int $boardid): string {
        global $DB;
        $text = '';
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'timeclosed ASC') as $step) {
            $text .= $step->label;
        }
        return $text;
    }

    /**
     * The same, from the last one.
     *
     * @param int $boardid What it looks at.
     * @return string
     */
    public static function by_closing_down(int $boardid): string {
        global $DB;
        $text = '';
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'timeclosed DESC') as $step) {
            $text .= $step->label;
        }
        return $text;
    }

    /**
     * The only step of a board, which refuses several.
     *
     * @param int $boardid What it looks at.
     * @return string
     */
    public static function only_step(int $boardid): string {
        global $DB;
        $step = $DB->get_record('local_traps_step', ['boardid' => $boardid], '*', MUST_EXIST);
        return $step->label;
    }

    /**
     * Each step weighs one more.
     *
     * @param int $boardid What it looks at.
     * @return void
     */
    public static function heavier(int $boardid): void {
        global $DB;
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $step) {
            $step->weight = $step->weight + 1;
            $DB->update_record('local_traps_step', $step);
        }
    }

    /**
     * The steps of a board in another one; the same record in each turn.
     *
     * @param int $fromid What it looks at.
     * @param int $toid What it looks at.
     * @return void
     */
    public static function copy_steps(int $fromid, int $toid): void {
        global $DB;
        $record = new \stdClass();
        $record->boardid = $toid;
        foreach ($DB->get_records('local_traps_step', ['boardid' => $fromid], 'weight') as $step) {
            $record->label = $step->label;
            $record->weight = $step->weight;
            $DB->insert_record('local_traps_step', $record);
        }
    }

    /**
     * A record that keeps in a turn what the one before gave it.
     *
     * @param int $fromid What it looks at.
     * @param int $toid What it looks at.
     * @return void
     */
    public static function copy_some(int $fromid, int $toid): void {
        global $DB;
        $record = new \stdClass();
        $record->boardid = $toid;
        $record->label = 'first';
        foreach ($DB->get_records('local_traps_step', ['boardid' => $fromid], 'weight') as $step) {
            if ($step->done) {
                $record->label = $step->label;
            }
            $DB->insert_record('local_traps_step', $record);
        }
    }

    /**
     * What a record had when it was made, and not when it is read.
     *
     * @param int $boardid What it looks at.
     * @return int
     */
    public static function before_adding(int $boardid): int {
        global $DB;
        $seen = ['before' => $DB->count_records('local_traps_step', ['boardid' => $boardid])];
        $DB->insert_record('local_traps_step', (object) ['boardid' => $boardid, 'label' => 'new']);
        return $seen['before'];
    }

    /**
     * A row with two names, which is one.
     *
     * @param int $stepid What it looks at.
     * @return int
     */
    public static function two_names(int $stepid): int {
        global $DB;
        $step = $DB->get_record('local_traps_step', ['id' => $stepid], '*', MUST_EXIST);
        $copy = $step;
        $copy->weight = 5;
        return $step->weight;
    }

    /**
     * The rows of a list that change through the variable of a loop.
     *
     * @param int $boardid What it looks at.
     * @return int
     */
    public static function changed_in_the_list(int $boardid): int {
        global $DB;
        $steps = $DB->get_records('local_traps_step', ['boardid' => $boardid]);
        foreach ($steps as $step) {
            $step->weight = 0;
        }
        $total = 0;
        foreach ($steps as $step) {
            $total += $step->weight;
        }
        return $total;
    }

    /**
     * The keys of a list that was filled, which are positions.
     *
     * @param int $boardid What it looks at.
     * @return int
     */
    public static function keys_of_a_filled_list(int $boardid): int {
        global $DB;
        $list = [];
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $step) {
            $list[] = $step;
        }
        $weight = 0;
        foreach ($list as $key => $step) {
            $weight = $DB->get_field('local_traps_step', 'weight', ['id' => $key]);
        }
        return (int) $weight;
    }

    /**
     * Goes on after something fails.
     *
     * @param int $boardid What it looks at.
     * @return int
     */
    public static function after_failing(int $boardid): int {
        global $DB;
        try {
            $DB->delete_records('local_traps_step', ['boardid' => $boardid]);
        } catch (\Exception $e) {
            return 0;
        }
        return 1;
    }

    /**
     * How many different labels a board has.
     */
    public static function labels_apart(int $boardid): int {
        global $DB;
        return $DB->count_records_select('local_traps_step', 'boardid = ?', [$boardid], 'COUNT(DISTINCT label)');
    }
}
