<?php
// Loans is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Loans is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * The service that lends something.
 *
 * @package    local_loans
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

namespace local_loans\external;

use core_external\external_api;
use core_external\external_function_parameters;
use core_external\external_single_structure;
use core_external\external_value;

/**
 * The service that lends something.
 */
class lend extends external_api {
    /**
     * What it takes.
     *
     * @return external_function_parameters
     */
    public static function execute_parameters(): external_function_parameters {
        return new external_function_parameters([
            'itemid' => new external_value(PARAM_INT, 'What is lent'),
            'userid' => new external_value(PARAM_INT, 'To whom'),
            'days' => new external_value(PARAM_INT, 'For how many days', VALUE_DEFAULT, 14),
        ]);
    }

    /**
     * Lends something to a person.
     *
     * @param int $itemid What is lent.
     * @param int $userid To whom.
     * @param int $days For how many days.
     * @return array
     */
    public static function execute(int $itemid, int $userid, int $days = 14): array {
        global $DB;
        $params = self::validate_parameters(self::execute_parameters(), [
            'itemid' => $itemid,
            'userid' => $userid,
            'days' => $days,
        ]);
        $item = $DB->get_record('local_loans_item', ['id' => $params['itemid']], '*', MUST_EXIST);
        $context = \context_course::instance($item->courseid);
        self::validate_context($context);
        require_capability('local/loans:manage', $context);
        if (!is_enrolled($context, $params['userid'], '', true)) {
            throw new \moodle_exception('notenrolled', 'local_loans');
        }
        $id = $DB->insert_record('local_loans_loan', (object) [
            'itemid' => $item->id,
            'userid' => $params['userid'],
            'timelent' => time(),
            'timedue' => time() + $params['days'] * DAYSECS,
        ]);
        \local_loans\event\item_lent::create([
            'objectid' => $id,
            'context' => $context,
            'relateduserid' => $params['userid'],
            'other' => ['itemid' => $item->id],
        ])->trigger();
        return ['id' => $id];
    }

    /**
     * What it answers.
     *
     * @return external_single_structure
     */
    public static function execute_returns(): external_single_structure {
        return new external_single_structure([
            'id' => new external_value(PARAM_INT, 'The loan'),
        ]);
    }
}
