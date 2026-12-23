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

/** Chooses the type of a course module to add: the activities and the materials of the build, each with what it is. */

import ButtonBase from "@mui/material/ButtonBase";
import Dialog from "@mui/material/Dialog";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";

import { IconTile } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import { type ModuleType, typeIcon, typeName } from "./types";

/** `<TypePicker types={types} open={open} onClose={close} onChoose={(type) => add(type)} />` */
export function TypePicker({ types, open, onClose, onChoose }: { readonly types: readonly ModuleType[]; readonly open: boolean; readonly onClose: () => void; readonly onChoose: (type: ModuleType) => void }) {
  const { t } = useI18n();
  const groups = (["activity", "material"] as const).map((kind) => ({ kind, types: types.filter((type) => type.enabled && type.kind === kind) })).filter((g) => g.types.length);
  return (
    <Dialog open={open} onClose={onClose} fullWidth maxWidth="sm">
      <DialogTitle>{t("builder.add")}</DialogTitle>
      <DialogContent>
        <Stack spacing={2.5}>
          {groups.map((group) => (
            <Stack key={group.kind} spacing={1}>
              <Typography variant="overline" color="text.secondary">
                {t(`builder.kind.${group.kind}`)}
              </Typography>
              {group.types.map((type) => (
                <ButtonBase
                  key={type.code}
                  onClick={() => onChoose(type)}
                  sx={{ justifyContent: "flex-start", gap: 2, p: 1.5, borderRadius: "var(--k-shape-large)", border: 1, borderColor: "divider", textAlign: "start", "&:hover": { bgcolor: "action.hover" } }}
                >
                  <IconTile name={typeIcon(type)} />
                  <Stack>
                    <Typography variant="subtitle2">{typeName(t, type)}</Typography>
                    <Typography variant="caption" color="text.secondary">
                      {type.summary}
                    </Typography>
                  </Stack>
                </ButtonBase>
              ))}
            </Stack>
          ))}
          {!groups.length ? <Typography color="text.secondary">{t("builder.add.none")}</Typography> : null}
        </Stack>
      </DialogContent>
    </Dialog>
  );
}
