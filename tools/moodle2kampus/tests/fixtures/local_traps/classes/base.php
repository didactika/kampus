<?php
// Traps is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Traps is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * What several kinds of board share, which other plugins may extend.
 *
 * @package    local_traps
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

namespace local_traps;

/**
 * What several kinds of board share, which other plugins may extend.
 */
abstract class base {
    /** How many steps fit. */
    const ROOM = 5;

    /**
     * Whether it has an end, which another kind may say in its own way.
     */
    public function has_end() {
        return false;
    }

    /**
     * How many it holds, which no other kind says.
     */
    final public function holds(): int {
        return 3;
    }

    /**
     * Asks what another kind may say.
     */
    public function is_closed() {
        return $this->has_end();
    }

    /**
     * Asks what no other kind says.
     */
    public function holds_more(): int {
        return $this->holds() + 1;
    }

    /**
     * What another kind may have more of.
     */
    public static function room(): int {
        return static::ROOM;
    }

    /**
     * What this one has.
     */
    public static function own_room(): int {
        return self::ROOM;
    }
}
