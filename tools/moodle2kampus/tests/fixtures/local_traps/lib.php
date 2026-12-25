<?php
// Traps is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
// as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
//
// Traps is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty
// of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

/**
 * The constants of the plugin of traps.
 *
 * @package    local_traps
 * @copyright  2026 Example Workshop <workshop@example.org>
 * @license    http://www.gnu.org/copyleft/gpl.html GNU GPL v3 or later
 */

defined('MOODLE_INTERNAL') || die();

if (!defined('TRAPS_LEAST')) {
    define('TRAPS_LEAST', 3);
}

if (PHP_INT_SIZE > 4) {
    define('TRAPS_MOST', 100);
} else {
    define('TRAPS_MOST', 10);
}
