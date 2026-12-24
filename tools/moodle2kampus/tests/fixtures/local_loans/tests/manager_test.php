<?php
// Loans is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Loans is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * Checks of the register.
 *
 * @package    local_loans
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

namespace local_loans;

/**
 * Checks of the register.
 *
 * @covers \local_loans\manager
 */
final class manager_test extends \advanced_testcase {
    /**
     * A thing is found by its identifier.
     */
    public function test_get_item(): void {
        $this->resetAfterTest();
        $this->setAdminUser();
        $course = $this->getDataGenerator()->create_course();
        $id = manager::add_item($course->id, 'CAM-01', 'Camera');
        $this->assertSame('Camera', manager::get_item($id)->name);
    }
}
