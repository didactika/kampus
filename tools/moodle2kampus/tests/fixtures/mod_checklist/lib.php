<?php
/**
 * What the platform calls in the checklist.
 *
 * @package    mod_checklist
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

/**
 * What the checklist can do.
 *
 * @param string $feature What is asked.
 * @return bool|null
 */
function checklist_supports($feature) {
    switch ($feature) {
        case FEATURE_MOD_INTRO:
            return true;
        default:
            return null;
    }
}

/**
 * Adds a checklist to a course.
 *
 * @param stdClass $data What the form says.
 * @return int
 */
function checklist_add_instance($data) {
    global $DB;
    $data->timemodified = time();
    return $DB->insert_record('checklist', $data);
}

/**
 * Changes a checklist.
 *
 * @param stdClass $data What the form says.
 * @return bool
 */
function checklist_update_instance($data) {
    global $DB;
    $data->id = $data->instance;
    $data->timemodified = time();
    return $DB->update_record('checklist', $data);
}

/**
 * Takes a checklist out of its course.
 *
 * @param int $id Which one.
 * @return bool
 */
function checklist_delete_instance($id) {
    global $DB;
    $DB->delete_records('checklist_entry', ['checklist' => $id]);
    $DB->delete_records('checklist', ['id' => $id]);
    return true;
}
