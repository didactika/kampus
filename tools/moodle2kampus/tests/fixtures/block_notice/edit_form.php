<?php
/**
 * The form of a notice.
 *
 * @package    block_notice
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

class block_notice_edit_form extends block_edit_form {
    /**
     * Its fields.
     *
     * @param MoodleQuickForm $mform The form.
     */
    protected function specific_definition($mform) {
        $mform->addElement('textarea', 'config_text', get_string('text', 'block_notice'));
        $mform->setType('config_text', PARAM_TEXT);
    }
}
