<?php
// Traps is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Traps is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * What a variable holds from one turn of a loop to the next.
 *
 * @package    local_traps
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

namespace local_traps;

/**
 * What a variable holds from one turn of a loop to the next.
 */
class loops {
    /**
     * What the steps of a board weigh together.
     *
     * @param int $boardid What it looks at.
     * @return int
     */
    public static function total_weight(int $boardid): int {
        global $DB;
        $total = 0;
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $step) {
            $total += $step->weight;
        }
        return $total;
    }

    /**
     * The label of the last step of a board; the last row wins.
     *
     * @param int $boardid What it looks at.
     * @return string|null
     */
    public static function last_label(int $boardid): ?string {
        global $DB;
        $last = null;
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $step) {
            $last = $step->label;
        }
        return $last;
    }

    /**
     * How many times the label is another one than that of the step before.
     *
     * @param int $boardid What it looks at.
     * @return int
     */
    public static function changes_of_label(int $boardid): int {
        global $DB;
        $previous = null;
        $changes = 0;
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $step) {
            if ($previous !== null && $previous !== $step->label) {
                $changes++;
            }
            $previous = $step->label;
        }
        return $changes;
    }

    /**
     * The first label that weighs more than a limit; it leaves early.
     *
     * @param int $boardid What it looks at.
     * @param int $limit What it looks at.
     * @return string
     */
    public static function first_over(int $boardid, int $limit): string {
        global $DB;
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $step) {
            if ($step->weight > $limit) {
                return $step->label;
            }
        }
        return '';
    }

    /**
     * How many steps are left to do before the first one that is closed.
     *
     * @param int $boardid What it looks at.
     * @return int
     */
    public static function open_before_closed(int $boardid): int {
        global $DB;
        $count = 0;
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $step) {
            if ($step->done) {
                continue;
            }
            if ($step->timeclosed) {
                break;
            }
            $count++;
        }
        return $count;
    }

    /**
     * The label of the last done step before the first pending one.
     *
     * @param int $boardid What it looks at.
     * @return string
     */
    public static function done_before_pending(int $boardid): string {
        global $DB;
        $skipped = null;
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $step) {
            if ($step->done) {
                $skipped = $step->label;
                continue;
            }
            if ($skipped !== null) {
                return $skipped;
            }
        }
        return 'none';
    }

    /**
     * The label a loop had when it was left.
     *
     * @param int $boardid What it looks at.
     * @return string
     */
    public static function label_where_left(int $boardid): string {
        global $DB;
        $label = 'none';
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $step) {
            $label = $step->label;
            if ($step->done) {
                $label = 'done';
                break;
            }
        }
        return $label;
    }

    /**
     * How many steps of a board weigh as much as another one of it, twice for each pair.
     *
     * @param int $boardid What it looks at.
     * @return int
     */
    public static function pairs(int $boardid): int {
        global $DB;
        $pairs = 0;
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $step) {
            $same = 0;
            foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $other) {
                if ($other->weight == $step->weight) {
                    $same++;
                }
            }
            $pairs += $same - 1;
        }
        return $pairs;
    }

    /**
     * The labels of a board, one after the other.
     *
     * @param int $boardid What it looks at.
     * @return string
     */
    public static function joined(int $boardid): string {
        global $DB;
        $text = '';
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $step) {
            $text .= $step->label . ';';
        }
        return $text;
    }

    /**
     * What the variable of a loop holds after it.
     *
     * @param int $boardid What it looks at.
     * @return string
     */
    public static function after_the_loop(int $boardid): string {
        global $DB;
        $step = null;
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $step) {
            $weight = $step->weight;
        }
        return $step->label;
    }

    /**
     * What a variable holds after a loop that may have given it a value.
     *
     * @param int $boardid What it looks at.
     * @return string
     */
    public static function one_of_two(int $boardid): string {
        global $DB;
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $step) {
            $label = $step->label;
        }
        return $label;
    }

    /**
     * A loop inside another one that leaves both.
     *
     * @param int $boardid What it looks at.
     * @return int
     */
    public static function left_two_levels(int $boardid): int {
        global $DB;
        $count = 0;
        foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $step) {
            foreach ($DB->get_records('local_traps_step', ['boardid' => $boardid], 'weight') as $other) {
                if ($other->weight > $step->weight) {
                    break 2;
                }
                $count++;
            }
        }
        return $count;
    }

    /**
     * How many times a weight is halved.
     *
     * @param int $weight What it looks at.
     * @return int
     */
    public static function halves(int $weight): int {
        $times = 0;
        while ($weight > 1) {
            $weight = $weight - 2;
            $times++;
        }
        return $times;
    }
}
