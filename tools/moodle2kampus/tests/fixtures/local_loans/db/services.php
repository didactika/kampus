<?php
// Loans is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Loans is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * The services of the register.
 *
 * @package    local_loans
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

defined('MOODLE_INTERNAL') || die();

$functions = [
    'local_loans_get_items' => [
        'classname' => 'local_loans\external\get_items',
        'description' => 'The things a course lends',
        'type' => 'read',
        'capabilities' => 'local/loans:view',
        'ajax' => true,
    ],
    'local_loans_lend' => [
        'classname' => 'local_loans\external\lend',
        'description' => 'Lends something to a person',
        'type' => 'write',
        'capabilities' => 'local/loans:manage',
        'ajax' => true,
    ],
];

$services = [
    'Register of loans' => [
        'functions' => ['local_loans_get_items', 'local_loans_lend'],
        'restrictedusers' => 1,
        'enabled' => 0,
    ],
];
