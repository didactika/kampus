<?php
/**
 * A notice in a page.
 *
 * @package    block_notice
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

class block_notice extends block_base {
    /**
     * Gives it its name.
     */
    public function init() {
        $this->title = get_string('pluginname', 'block_notice');
    }

    /**
     * What it shows.
     *
     * @return stdClass
     */
    public function get_content() {
        if ($this->content !== null) {
            return $this->content;
        }
        $this->content = new stdClass();
        $this->content->text = format_text($this->config->text ?? '');
        $this->content->footer = '';
        return $this->content;
    }

    /**
     * Where it goes.
     *
     * @return array
     */
    public function applicable_formats() {
        return ['site' => true, 'course-view' => true];
    }
}
