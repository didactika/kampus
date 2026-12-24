<?php
// Loans is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Loans is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * Reminds whoever has something past its time.
 *
 * @package    local_loans
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

namespace local_loans\task;

/**
 * Reminds whoever has something past its time.
 */
class send_reminders extends \core\task\scheduled_task {
    /**
     * Its name.
     *
     * @return string
     */
    public function get_name() {
        return get_string('taskreminders', 'local_loans');
    }

    /**
     * Sends the reminders.
     */
    public function execute() {
        global $DB;
        if (!get_config('local_loans', 'remind')) {
            return;
        }
        $rows = $DB->get_recordset_select('local_loans_loan', 'timereturned IS NULL AND timedue < ?', [time()]);
        foreach ($rows as $loan) {
            $message = new \core\message\message();
            $message->component = 'local_loans';
            $message->name = 'overdue';
            $message->userto = $loan->userid;
            message_send($message);
        }
        $rows->close();
    }
}
