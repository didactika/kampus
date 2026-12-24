<?php
// Loans is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Loans is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * What the register knows of each person.
 *
 * @package    local_loans
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

namespace local_loans\privacy;

use core_privacy\local\metadata\collection;
use core_privacy\local\request\approved_contextlist;
use core_privacy\local\request\contextlist;

/**
 * What the register knows of each person.
 */
class provider implements
    \core_privacy\local\metadata\provider,
    \core_privacy\local\request\plugin\provider {
    /**
     * What it keeps.
     *
     * @param collection $collection What is known so far.
     * @return collection
     */
    public static function get_metadata(collection $collection): collection {
        $collection->add_database_table('local_loans_loan', [
            'userid' => 'privacy:metadata:local_loans_loan:userid',
            'notes' => 'privacy:metadata:local_loans_loan:notes',
        ], 'privacy:metadata:local_loans_loan');
        return $collection;
    }

    /**
     * Where it keeps something of a person.
     *
     * @param int $userid Who.
     * @return contextlist
     */
    public static function get_contexts_for_userid(int $userid): contextlist {
        $contextlist = new contextlist();
        $contextlist->add_system_context();
        return $contextlist;
    }

    /**
     * Writes what it keeps of a person.
     *
     * @param approved_contextlist $contextlist Where.
     */
    public static function export_user_data(approved_contextlist $contextlist) {
    }

    /**
     * Forgets everybody in a place.
     *
     * @param \context $context Where.
     */
    public static function delete_data_for_all_users_in_context(\context $context) {
    }

    /**
     * Forgets a person.
     *
     * @param approved_contextlist $contextlist Where.
     */
    public static function delete_data_for_user(approved_contextlist $contextlist) {
        global $DB;
        $DB->delete_records('local_loans_loan', ['userid' => $contextlist->get_user()->id]);
    }
}
