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
// @package   web
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** A widget of a page template or of a preview, shown by its name: an arrangement, with nobody's content in it. */

import Box from "@mui/material/Box";
import Typography from "@mui/material/Typography";

import { Icon } from "@kampus/ui";

/** `<WidgetPlaceholder icon="notifications" name="Notifications" about="The latest notifications" />` */
export function WidgetPlaceholder({ icon, name, about }: { readonly icon: string; readonly name: string; readonly about: string }) {
  return (
    <Box sx={{ blockSize: "100%", display: "grid", placeItems: "center", textAlign: "center", p: 2, border: 1, borderStyle: "dashed", borderColor: "divider", borderRadius: "var(--k-shape-large)", bgcolor: "action.hover" }}>
      <Box>
        <Icon name={icon} />
        <Typography variant="subtitle1" component="p" sx={{ mt: 0.5 }}>
          {name}
        </Typography>
        <Typography variant="caption" color="text.secondary" component="p">
          {about}
        </Typography>
      </Box>
    </Box>
  );
}
