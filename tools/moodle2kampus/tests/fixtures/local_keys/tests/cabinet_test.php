<?php
// Keys is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Keys is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * Checks of the cabinet.
 *
 * @package    local_keys
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

namespace local_keys;

/**
 * Checks of the cabinet.
 *
 * @covers \local_keys\cabinet
 */
final class cabinet_test extends \basic_testcase {
    /**
     * The code of a new key.
     */
    public function test_next_code(): void {
        $this->assertSame('K-001', cabinet::next_code(''));
        $this->assertSame('K-009', cabinet::next_code('K-008'));
        $this->assertSame('LAB-1000', cabinet::next_code('LAB-999'));
    }

    /**
     * Rooms in one line.
     */
    public function test_rooms_line(): void {
        $this->assertSame('Aula 1, taller', cabinet::rooms_line([' taller', 'Aula 1', '', 'taller']));
    }
}
