<?php
// Loans is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Loans is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * Lends things and takes them back.
 *
 * @package    local_loans
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

namespace local_loans;

/**
 * Lends things and takes them back.
 */
class manager {
    /** @var string The table of what is lent. */
    const TABLE_ITEM = 'local_loans_item';

    /** @var string The table of the loans. */
    const TABLE_LOAN = 'local_loans_loan';

    /** @var int The longest list of things. */
    const LIMIT = 200;

    /**
     * Something a course lends.
     *
     * @param int $itemid Which one.
     * @return \stdClass
     */
    public static function get_item(int $itemid): \stdClass {
        global $DB;
        return $DB->get_record(self::TABLE_ITEM, ['id' => $itemid], '*', MUST_EXIST);
    }

    /**
     * The things a course lends, by name.
     *
     * @param int $courseid The course.
     * @return array
     */
    public static function get_items(int $courseid): array {
        global $DB;
        return $DB->get_records(self::TABLE_ITEM, ['courseid' => $courseid, 'visible' => 1], 'name ASC', '*', 0, self::LIMIT);
    }

    /**
     * Adds something a course lends.
     *
     * @param int $courseid The course.
     * @param string $code Its code.
     * @param string $name Its name.
     * @param int $quantity How many there are.
     * @return int
     */
    public static function add_item(int $courseid, string $code, string $name, int $quantity = 1): int {
        global $DB, $USER;
        $context = \context_course::instance($courseid);
        require_capability('local/loans:manage', $context);
        $item = new \stdClass();
        $item->courseid = $courseid;
        $item->code = $code;
        $item->name = $name;
        $item->quantity = $quantity;
        $item->usermodified = $USER->id;
        $item->timecreated = time();
        $item->timemodified = time();
        return $DB->insert_record(self::TABLE_ITEM, $item);
    }

    /**
     * Whether somebody still has something.
     *
     * @param int $itemid What.
     * @param int $userid Who.
     * @return bool
     */
    public static function has_loan(int $itemid, int $userid): bool {
        global $DB;
        return $DB->record_exists(self::TABLE_LOAN, ['itemid' => $itemid, 'userid' => $userid, 'timereturned' => null]);
    }

    /**
     * How many loans something has had.
     *
     * @param int $itemid What.
     * @return int
     */
    public static function count_loans(int $itemid): int {
        global $DB;
        return $DB->count_records(self::TABLE_LOAN, ['itemid' => $itemid]);
    }

    /**
     * Notes that something came back.
     *
     * @param int $loanid The loan.
     */
    public static function take_back(int $loanid): void {
        global $DB;
        $DB->set_field(self::TABLE_LOAN, 'timereturned', time(), ['id' => $loanid]);
    }

    /**
     * Stops lending something, and forgets its loans.
     *
     * @param int $itemid What.
     */
    public static function delete_item(int $itemid): void {
        global $DB;
        $DB->delete_records(self::TABLE_LOAN, ['itemid' => $itemid]);
        $DB->delete_records(self::TABLE_ITEM, ['id' => $itemid]);
    }

    /**
     * Whether whoever asks may lend the things of a course.
     *
     * @param int $courseid The course.
     * @return bool
     */
    public static function can_manage(int $courseid): bool {
        return has_capability('local/loans:manage', \context_course::instance($courseid));
    }

    /**
     * The names of the states of a loan.
     *
     * @return array
     */
    public static function states(): array {
        return ['lent' => 'Lent', 'overdue' => 'Overdue', 'returned' => 'Returned'];
    }

    /**
     * The state of a loan at a moment.
     *
     * @param int|null $timereturned When it came back.
     * @param int $timedue When it has to.
     * @param int $now The moment.
     * @return string
     */
    public static function state(?int $timereturned, int $timedue, int $now): string {
        if ($timereturned !== null) {
            return 'returned';
        }
        return $timedue < $now ? 'overdue' : 'lent';
    }

    /**
     * What a person has borrowed too long, with the name of each thing.
     *
     * @param int $userid Who.
     * @return array
     */
    public static function overdue(int $userid): array {
        global $DB;
        $sql = "SELECT l.id, i.name, l.timedue
                  FROM {local_loans_loan} l
                  JOIN {local_loans_item} i ON i.id = l.itemid
                 WHERE l.userid = :userid AND l.timereturned IS NULL AND l.timedue < :now
              ORDER BY l.timedue";
        return $DB->get_records_sql($sql, ['userid' => $userid, 'now' => time()]);
    }
}
