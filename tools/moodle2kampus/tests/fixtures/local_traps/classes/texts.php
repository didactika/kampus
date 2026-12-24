<?php
// Traps is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Traps is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * Texts that are numbers, blanks and the text of a zero.
 *
 * @package    local_traps
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

namespace local_traps;

/**
 * Texts that are numbers, blanks and the text of a zero.
 */
class texts {
    /**
     * Whether a text counts as true, which that of a zero does not.
     *
     * @param string $label What it looks at.
     * @return bool
     */
    public static function counts(string $label): bool {
        return (bool) $label;
    }

    /**
     * The text of a zero is taken for none.
     *
     * @param string $label What it looks at.
     * @return string
     */
    public static function or_none(string $label): string {
        if (!$label) {
            return 'none';
        }
        return $label;
    }

    /**
     * A text against another one that is no number.
     *
     * @param string $label What it looks at.
     * @return bool
     */
    public static function is_open(string $label): bool {
        return $label == 'open';
    }

    /**
     * A text against that of a number, with its type.
     *
     * @param string $label What it looks at.
     * @return bool
     */
    public static function is_ten(string $label): bool {
        return $label === '10';
    }

    /**
     * A text against that of a number: 10.0 is the same.
     *
     * @param string $label What it looks at.
     * @return bool
     */
    public static function is_ten_loosely(string $label): bool {
        return $label == '10';
    }

    /**
     * Two texts that may be numbers.
     *
     * @param string $label What it looks at.
     * @param string $other What it looks at.
     * @return bool
     */
    public static function is_same(string $label, string $other): bool {
        return $label == $other;
    }

    /**
     * A text against an empty one, which that of a zero is not.
     *
     * @param string $label What it looks at.
     * @return bool
     */
    public static function is_empty_text(string $label): bool {
        return $label == '';
    }

    /**
     * The number a text starts with.
     *
     * @param string $label What it looks at.
     * @return int
     */
    public static function number_of(string $label): int {
        return (int) $label;
    }

    /**
     * A half, which may have decimals.
     *
     * @param int $weight What it looks at.
     * @return float
     */
    public static function half(int $weight): float {
        return $weight / 2;
    }

    /**
     * A half without its decimals.
     *
     * @param int $weight What it looks at.
     * @return int
     */
    public static function half_down(int $weight): int {
        return intdiv($weight, 2);
    }

    /**
     * What is left of a division, with the sign of the number.
     *
     * @param int $weight What it looks at.
     * @return int
     */
    public static function rest(int $weight): int {
        return $weight % 3;
    }

    /**
     * A text without the blanks around it.
     *
     * @param string $label What it looks at.
     * @return string
     */
    public static function clean(string $label): string {
        return trim($label);
    }

    /**
     * A text in small letters, only those without accents.
     *
     * @param string $label What it looks at.
     * @return string
     */
    public static function small(string $label): string {
        return strtolower($label);
    }

    /**
     * In how many pieces a text is cut.
     *
     * @param string $label What it looks at.
     * @return int
     */
    public static function parts(string $label): int {
        return count(explode(',', $label));
    }

    /**
     * Falls from one case to the next.
     *
     * @param int $weight What it looks at.
     * @return int
     */
    public static function size(int $weight): int {
        $size = 0;
        switch ($weight) {
            case 1:
                $size = $size + 1;
            case 2:
                $size = $size + 2;
                break;
            default:
                $size = 9;
        }
        return $size;
    }

    /**
     * Each case with its end.
     *
     * @param int $weight What it looks at.
     * @return string
     */
    public static function size_name(int $weight): string {
        switch ($weight) {
            case 1:
            case 2:
                $name = 'small';
                break;
            case 3:
                $name = 'medium';
                break;
            default:
                $name = 'large';
        }
        return $name;
    }

    /**
     * A label, ready for a page.
     */
    public static function shown(string $label): string {
        return s($label);
    }

    /**
     * A label with marks around it.
     */
    public static function marked(string $label): string {
        $shown = s($label);
        return '<b>' . $shown . '</b>';
    }

    /**
     * A part of a statement.
     */
    public static function in_order(string $alias): string {
        return ", CASE WHEN {$alias}.done = 1 THEN 0 ELSE 1 END DESC";
    }
}
