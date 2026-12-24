<?php
// Loans is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Loans is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * What the register does when something happens.
 *
 * @package    local_loans
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

namespace local_loans;

/**
 * What the register does when something happens.
 */
class observer {
    /**
     * Whoever leaves a course gives back what they borrowed there.
     *
     * @param \core\event\user_enrolment_deleted $event What happened.
     */
    public static function enrolment_deleted(\core\event\user_enrolment_deleted $event): void {
        global $DB;
        foreach (manager::get_items($event->courseid) as $item) {
            $DB->set_field('local_loans_loan', 'timereturned', time(), [
                'itemid' => $item->id,
                'userid' => $event->relateduserid,
                'timereturned' => null,
            ]);
        }
    }

    /**
     * Counts who looks.
     *
     * @param \core\event\course_viewed $event What happened.
     */
    public static function course_viewed(\core\event\course_viewed $event): void {
        \cache::make('local_loans', 'lentcount')->delete($event->courseid);
    }
}
