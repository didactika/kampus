// ------------------------------------------------------------------------------
//
//     _  __    _    __  __ ____  _   _ ____
//    | |/ /   / \  |  \/  |  _ \| | | / ___|
//    | ' /   / _ \ | |\/| | |_) | | | \___ \
//    | . \  / ___ \| |  | |  __/| |_| |___) |
//    |_|\_\/_/   \_\_|  |_|_|    \___/|____/
//
//    Knowledge Academic Modular Platform for Universal Study
//
// ------------------------------------------------------------------------------
//
// This file is part of Kampus - https://github.com/didactika/kampus
//
// Kampus is free software: you can redistribute it and/or modify it under the terms of the
// GNU Affero General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// Kampus is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without
// even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License along with Kampus.
// If not, see <https://www.gnu.org/licenses/>.
//
// @package   web/ui
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------


/**
 * Writes `src/icons/symbols.generated.ts`: the Material Symbols the design system uses (rounded, weight 400) as SVG
 * text, so any bundler takes them as plain code. Run it with `npm run icons -w @kampus/ui` after changing the list.
 */

import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";

/** The icons of the design system, by their name in Material Symbols; one that ends in `_fill` is the filled one. */
const NAMES = [
  "account_tree",
  "add",
  "add_circle",
  "add_link",
  "add_moderator",
  "add_row_above",
  "archive",
  "assignment_turned_in",
  "bar_chart",
  "arrow_back",
  "arrow_downward",
  "arrow_forward",
  "arrow_upward",
  "article",
  "assignment",
  "attach_file",
  "auto_stories",
  "block",
  "bolt",
  "bookmark",
  "brightness_auto",
  "calculate",
  "calendar_month",
  "campaign",
  "calendar_view_month",
  "calendar_view_week",
  "checklist",
  "event_busy",
  "event_repeat",
  "fact_check",
  "how_to_vote",
  "library_add",
  "list_alt",
  "notes",
  "pin",
  "policy",
  "rss_feed",
  "today",
  "view_agenda",
  "cancel",
  "category",
  "check",
  "check_circle",
  "chevron_left",
  "chevron_right",
  "clock_loader_40",
  "close",
  "cloud_upload",
  "code",
  "content_copy",
  "create_new_folder",
  "dark_mode",
  "dashboard",
  "dashboard_customize",
  "delete",
  "delete_forever",
  "description",
  "devices",
  "diversity_3",
  "do_not_disturb_on",
  "done_all",
  "download",
  "draft",
  "drag_indicator",
  "drive_file_move",
  "edit",
  "edit_note",
  "edit_square",
  "error",
  "event",
  "extension",
  "filter_alt_off",
  "filter_list",
  "folder",
  "folder_zip",
  "folder_open",
  "format_bold",
  "format_h2",
  "format_h3",
  "format_italic",
  "format_list_bulleted",
  "format_list_numbered",
  "format_quote",
  "format_underlined",
  "functions",
  "grading",
  "gavel",
  "grid_view",
  "group",
  "group_add",
  "groups",
  "hard_drive",
  "help",
  "hide_image",
  "history",
  "home",
  "how_to_reg",
  "inbox",
  "info",
  "inventory_2",
  "keep",
  "keep_off",
  "key",
  "keyboard_arrow_down",
  "keyboard_arrow_up",
  "language",
  "light_mode",
  "horizontal_rule",
  "image",
  "link",
  "table",
  "link_off",
  "lock",
  "lock_open",
  "login",
  "logout",
  "forum",
  "mail",
  "notifications_active",
  "notifications_off",
  "person_off",
  "mark_email_read",
  "mark_email_unread",
  "menu",
  "menu_book",
  "mobile_lock_portrait",
  "more_horiz",
  "more_time",
  "more_vert",
  "notifications",
  "open_in_new",
  "palette",
  "passkey",
  "pause_circle",
  "person",
  "person_add",
  "person_remove",
  "photo_camera",
  "play_circle",
  "public",
  "publish",
  "radio_button_unchecked",
  "refresh",
  "remove",
  "remove_moderator",
  "restart_alt",
  "restore_from_trash",
  "rocket_launch",
  "save",
  "schedule",
  "schedule_send",
  "school",
  "rule",
  "science",
  "search",
  "send",
  "settings",
  "shield",
  "shield_person",
  "smart_toy",
  "sort",
  "star",
  "star_fill",
  "space_dashboard",
  "strikethrough_s",
  "subdirectory_arrow_right",
  "sync",
  "table_view",
  "task_alt",
  "text_fields",
  "toc",
  "translate",
  "trending_up",
  "tune",
  "undo",
  "upload",
  "upload_file",
  "verified",
  "view_list",
  "view_sidebar",
  "visibility",
  "visibility_off",
  "warning",
  "widgets",
  "workspaces",
  "zoom_in",
  "zoom_out",
];

const require = createRequire(import.meta.url);
const header = readFileSync(new URL("../src/icons/registry.ts", import.meta.url), "utf8").split("\n").slice(0, 33).join("\n");
const entries = NAMES.map((name) => {
  const svg = readFileSync(require.resolve(`@material-symbols/svg-400/rounded/${name.replace(/_fill$/, "-fill")}.svg`), "utf8");
  const path = /<path d="([^"]+)"/.exec(svg)?.[1];
  if (!path) throw new Error(`no path in ${name}`);
  return `  ${name}: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -960 960 960"><path d="${path}"/></svg>',`;
});
writeFileSync(
  new URL("../src/icons/symbols.generated.ts", import.meta.url),
  `${header}

/** Material Symbols (Apache License 2.0), rounded, weight 400. Written by \`scripts/generate-icons.ts\`; do not edit. */
export const SYMBOLS: Readonly<Record<string, string>> = {
${entries.join("\n")}
};
`,
);
