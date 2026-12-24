<?php
// Loans is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Loans is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * What the platform calls in the register.
 *
 * @package    local_loans
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

/**
 * Adds the register to the menu of a course.
 *
 * @param navigation_node $navigation The menu.
 * @param stdClass $course The course.
 * @param context_course $context Its place.
 */
function local_loans_extend_navigation_course($navigation, $course, $context) {
    if (has_capability('local/loans:view', $context)) {
        $url = new moodle_url('/local/loans/index.php', ['courseid' => $course->id]);
        $navigation->add(get_string('pluginname', 'local_loans'), $url);
    }
}

/**
 * How many days something is lent for.
 *
 * @return int
 */
function local_loans_days() {
    return (int) get_config('local_loans', 'days');
}
