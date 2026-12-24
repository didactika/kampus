<?php
// Keys is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Keys is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * The keys of the rooms.
 *
 * @package    local_keys
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

namespace local_keys;

/**
 * The keys of the rooms.
 */
class cabinet {
    /** @var string The table of the keys. */
    const TABLE = 'local_keys_key';

    /**
     * Hangs a key.
     *
     * @param string $code Its code.
     * @param string $room The room it opens.
     * @return int
     */
    public static function hang(string $code, string $room): int {
        global $DB;
        return $DB->insert_record(self::TABLE, (object) ['code' => $code, 'room' => $room, 'timecreated' => time()]);
    }

    /**
     * A key by its identifier.
     *
     * @param int $keyid Which one.
     * @return \stdClass
     */
    public static function get_key(int $keyid): \stdClass {
        global $DB;
        return $DB->get_record(self::TABLE, ['id' => $keyid], '*', MUST_EXIST);
    }

    /**
     * The code of the key that goes after another one: K-009 after K-008.
     *
     * @param string $code The code of the last key, or nothing when there is none.
     * @return string
     */
    public static function next_code(string $code): string {
        if ($code === '') {
            return 'K-001';
        }
        [$prefix, $number] = explode('-', $code, 2);
        return $prefix . '-' . str_pad((string) ((int) $number + 1), 3, '0', STR_PAD_LEFT);
    }

    /**
     * Some rooms in one line, each one once and in order.
     *
     * @param string[] $rooms The rooms.
     * @return string
     */
    public static function rooms_line(array $rooms): string {
        $once = array_unique(array_filter(array_map('trim', $rooms)));
        natcasesort($once);
        return implode(', ', $once);
    }
}
