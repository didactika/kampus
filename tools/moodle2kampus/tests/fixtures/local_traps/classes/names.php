<?php
// Traps is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Traps is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * Which value a name has: shadowed, on a condition, shared or remembered.
 *
 * @package    local_traps
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

namespace local_traps;

/**
 * Which value a name has: shadowed, on a condition, shared or remembered.
 */
class names {
    /**
     * A parameter that is given another value, and on a condition the first one again.
     *
     * @param int $weight What it looks at.
     * @return int
     */
    public static function shadowed(int $weight): int {
        $kept = $weight;
        $weight = $weight * 2;
        if ($kept > 3) {
            $weight = $kept;
        }
        return $weight + $kept;
    }

    /**
     * A variable each block names.
     *
     * @param bool $first What it looks at.
     * @param bool $second What it looks at.
     * @return int
     */
    public static function one_of_three(bool $first, bool $second): int {
        if ($first) {
            $which = 1;
        } else if ($second) {
            $which = 2;
        } else {
            $which = 3;
        }
        return $which;
    }

    /**
     * A variable that is nothing until a condition holds.
     *
     * @param int $weight What it looks at.
     * @return int
     */
    public static function found_or_not(int $weight): int {
        $found = null;
        if ($weight > 3) {
            $found = $weight;
        }
        if ($found === null) {
            return -1;
        }
        return $found;
    }

    /**
     * A parameter that a block inside another one gives a value.
     *
     * @param int|null $limit What it looks at.
     * @param bool $any What it looks at.
     * @return int
     */
    public static function filled_inside(?int $limit, bool $any): int {
        if ($any) {
            if ($limit === null) {
                $limit = 7;
            }
        }
        return $limit ?? 1;
    }

    /**
     * Two variables of which each block changes one.
     *
     * @param bool $first What it looks at.
     * @return int
     */
    public static function given_both(bool $first): int {
        $one = 1;
        $two = 10;
        if ($first) {
            $one = 5;
        } else {
            $two = 50;
        }
        return $one + $two;
    }

    /**
     * A variable that is forgotten on a condition.
     *
     * @param bool $first What it looks at.
     * @return int
     */
    public static function forgotten(bool $first): int {
        $one = 1;
        if ($first) {
            unset($one);
        }
        return isset($one) ? $one : 0;
    }

    /**
     * A name that is another one for the same value.
     *
     * @param int $weight What it looks at.
     * @return int
     */
    public static function by_reference(int $weight): int {
        $other = &$weight;
        $other = 5;
        return $weight;
    }

    /**
     * A parameter that changes the variable of whoever calls it.
     *
     * @param int $weight What it looks at.
     * @return void
     */
    public static function doubles(int &$weight): void {
        $weight = $weight * 2;
    }

    /**
     * What is remembered from one call to the next.
     *
     * @param int $weight What it looks at.
     * @return int
     */
    public static function times_called(int $weight): int {
        static $times = 0;
        $times = $times + $weight;
        return $times;
    }

    /**
     * A variable that changes in the middle of an expression.
     *
     * @param int $weight What it looks at.
     * @return int
     */
    public static function in_the_middle(int $weight): int {
        return $weight + ($weight = 5);
    }

    /**
     * A record that is copied, which leaves the first one as it was.
     *
     * @param int $weight What it looks at.
     * @return int
     */
    public static function copied_list(int $weight): int {
        $one = ['weight' => $weight];
        $two = $one;
        $two['weight'] = 50;
        return $one['weight'] + $two['weight'];
    }

    /**
     * How many steps of a board weigh more than a limit, ten when nobody says it.
     *
     * @param int $boardid What it looks at.
     * @param int $limit What it looks at.
     * @return int
     */
    public static function heavier_than(int $boardid, int $limit = 10): int {
        global $DB;
        return $DB->count_records_select('local_traps_step', 'boardid = ? AND weight > ?', [$boardid, $limit]);
    }

    /**
     * The same with the limit nobody says.
     *
     * @param int $boardid What it looks at.
     * @return int
     */
    public static function heavy(int $boardid): int {
        return self::heavier_than($boardid);
    }
}
