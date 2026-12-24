<?php
// Loans is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Loans is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * The page of what a course lends.
 *
 * @package    local_loans
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

require('../../config.php');

$courseid = required_param('courseid', PARAM_INT);
$course = get_course($courseid);
$context = context_course::instance($course->id);

require_login($course);
require_capability('local/loans:view', $context);

$PAGE->set_url('/local/loans/index.php', ['courseid' => $course->id]);
$PAGE->set_title(get_string('pluginname', 'local_loans'));

$items = array_values(\local_loans\manager::get_items($course->id));

echo $OUTPUT->header();
echo $OUTPUT->render_from_template('local_loans/items', ['items' => $items, 'hasitems' => !empty($items)]);
echo $OUTPUT->footer();
