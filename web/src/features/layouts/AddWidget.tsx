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

"use client";

/** Chooses a widget to add to a page, among those the person may add, each with its icon and what it is for. */

import Box from "@mui/material/Box";
import Card from "@mui/material/Card";
import CardActionArea from "@mui/material/CardActionArea";
import Dialog from "@mui/material/Dialog";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Grid from "@mui/material/Grid";
import Typography from "@mui/material/Typography";

import { IconTile, useIconShapes } from "@kampus/ui";

import type { AvailableWidget } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";

/** The props of `AddWidget`. */
export interface AddWidgetProps {
  readonly open: boolean;
  readonly widgets: readonly AvailableWidget[];
  readonly onChoose: (widget: AvailableWidget) => void;
  readonly onClose: () => void;
}

/** `<AddWidget open={adding} widgets={offered} onChoose={add} onClose={close} />` */
export function AddWidget({ open, widgets, onChoose, onClose }: AddWidgetProps) {
  const { t, or } = useI18n();
  const shapes = useIconShapes();
  return (
    <Dialog open={open} onClose={onClose} maxWidth="sm" fullWidth>
      <DialogTitle>{t("dashboard.add.title")}</DialogTitle>
      <DialogContent>
        <Grid container spacing={1.5}>
          {widgets.map((widget) => (
            <Grid key={widget.code} size={{ xs: 12, sm: 6 }}>
              <Card sx={{ blockSize: "100%" }}>
                <CardActionArea sx={{ p: 2, blockSize: "100%", display: "flex", alignItems: "flex-start", justifyContent: "flex-start", gap: 1.5 }} onClick={() => onChoose(widget)}>
                  <IconTile name={Object.hasOwn(shapes, widget.code) ? widget.code : widget.icon || "widgets"} />
                  <Box>
                    <Typography variant="subtitle2">{or(`${widget.code}.name`, widget.code)}</Typography>
                    <Typography variant="caption" color="text.secondary">
                      {or(`${widget.code}.about`, widget.summary)}
                    </Typography>
                  </Box>
                </CardActionArea>
              </Card>
            </Grid>
          ))}
        </Grid>
      </DialogContent>
    </Dialog>
  );
}
