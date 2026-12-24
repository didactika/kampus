<?php
// Loans is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Loans is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * The changes of the tables.
 *
 * @package    local_loans
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

/**
 * Brings the tables of an older release to this one.
 *
 * @param int $oldversion The version installed.
 * @return bool
 */
function xmldb_local_loans_upgrade($oldversion) {
    global $DB;

    $dbman = $DB->get_manager();

    if ($oldversion < 2026030200) {
        $table = new xmldb_table('local_loans_item');
        $field = new xmldb_field('price', XMLDB_TYPE_NUMBER, '10, 2', null, null, null, null, 'quantity');
        if (!$dbman->field_exists($table, $field)) {
            $dbman->add_field($table, $field);
        }
        upgrade_plugin_savepoint(true, 2026030200, 'local', 'loans');
    }

    if ($oldversion < 2026050100) {
        $table = new xmldb_table('local_loans_loan');
        $index = new xmldb_index('user-returned', XMLDB_INDEX_NOTUNIQUE, ['userid', 'timereturned']);
        if (!$dbman->index_exists($table, $index)) {
            $dbman->add_index($table, $index);
        }
        $DB->set_field('local_loans_loan', 'quantity', 1, ['quantity' => 0]);
        upgrade_plugin_savepoint(true, 2026050100, 'local', 'loans');
    }

    return true;
}
