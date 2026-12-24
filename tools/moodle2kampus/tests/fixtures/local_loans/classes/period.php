<?php
// Loans is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Loans is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * How long something is lent.
 *
 * @package    local_loans
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

namespace local_loans;

/**
 * How long something is lent.
 */
class period {
    /** @var int The days it lasts. */
    private int $days;

    /** @var string What it is called. */
    private string $name;

    /**
     * A period.
     *
     * @param int $days The days it lasts.
     * @param string $name What it is called.
     */
    public function __construct(int $days, string $name = '') {
        $this->days = $days;
        $this->name = $name;
    }

    /**
     * The days it lasts.
     *
     * @return int
     */
    public function get_days(): int {
        return $this->days;
    }

    /**
     * What it is called.
     *
     * @return string
     */
    public function get_name(): string {
        return $this->name;
    }

    /**
     * Whether it is longer than a week.
     *
     * @return bool
     */
    public function is_long(): bool {
        return $this->days > 7;
    }
}
