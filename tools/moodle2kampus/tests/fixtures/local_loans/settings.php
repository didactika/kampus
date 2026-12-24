<?php
// Loans is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Loans is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * The settings of the register.
 *
 * @package    local_loans
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

defined('MOODLE_INTERNAL') || die();

if ($hassiteconfig) {
    $settings = new admin_settingpage('local_loans', new lang_string('pluginname', 'local_loans'));
    $ADMIN->add('localplugins', $settings);

    $settings->add(new admin_setting_heading(
        'local_loans/reminders',
        new lang_string('reminders', 'local_loans'),
        ''
    ));
    $settings->add(new admin_setting_configcheckbox(
        'local_loans/remind',
        new lang_string('remind', 'local_loans'),
        new lang_string('remind_desc', 'local_loans'),
        1
    ));
    $settings->add(new admin_setting_configtext(
        'local_loans/days',
        new lang_string('days', 'local_loans'),
        new lang_string('days_desc', 'local_loans'),
        14,
        PARAM_INT
    ));
    $settings->add(new admin_setting_configselect(
        'local_loans/order',
        new lang_string('order', 'local_loans'),
        '',
        'name',
        ['name' => new lang_string('name'), 'code' => new lang_string('code', 'local_loans')]
    ));
    $settings->add(new admin_setting_configpasswordunmask(
        'local_loans/secret',
        new lang_string('secret', 'local_loans'),
        '',
        ''
    ));
}
