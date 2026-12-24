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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * The field of a setting that is a list, such as the options of a question: each row with its fields, added, taken away
 * and moved. A list of one short text for each row is written line by line, and pressing Enter goes on to the next.
 */

import Box from "@mui/material/Box";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useEffect, useId, useRef } from "react";

import { Button, Icon, moved, OrderButtons, VisuallyHidden } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import { settingHint, settingName } from "../../../i18n/names";
import { newRow, rowsOf, type RowsKind } from "./rows";
import { SettingControl, type SettingControlProps } from "./SettingControl";

/** The props of `RowsControl`. */
export interface RowsControlProps extends Pick<SettingControlProps, "value" | "onChange" | "disabled" | "installed" | "scope"> {
  readonly setting: { readonly key: string; readonly summary: string; readonly kind: RowsKind };
}

/** `<RowsControl setting={setting} value={rows} onChange={set} disabled={false} installed={{}} />` */
export function RowsControl({ setting, value, onChange, disabled, installed, scope }: RowsControlProps) {
  const { t } = useI18n();
  const own = useId();
  const list = useRef<HTMLUListElement>(null);
  const added = useRef(false);
  const { kind, key } = setting;
  const rows = rowsOf(value);
  const full = rows.length >= kind.max;
  const single = kind.fields.length === 1;

  // A row just added is where the person goes on writing.
  useEffect(() => {
    if (added.current) list.current?.lastElementChild?.querySelector<HTMLElement>("input, textarea, [role=textbox]")?.focus();
    added.current = false;
  }, [rows.length]);
  const add = () => {
    added.current = true;
    onChange([...rows, newRow(kind)]);
  };

  return (
    <Stack spacing={1} sx={{ alignItems: "flex-start", inlineSize: "100%" }}>
      <Box ref={list} component="ul" aria-label={settingName(t, key, setting.summary)} sx={{ listStyle: "none", m: 0, p: 0, display: "grid", gap: 1, inlineSize: "100%" }}>
        {rows.map((row, at) => {
          const n = at + 1;
          return (
            <Box
              component="li"
              key={row.id}
              onKeyDown={(event) => {
                if (event.key !== "Enter" || !single || (event.target as Element).tagName !== "INPUT") return;
                event.preventDefault();
                if (!full && at === rows.length - 1) add();
              }}
              sx={{ display: "flex", gap: 1, alignItems: single ? "center" : "flex-start", ...(single ? {} : { p: 1.5, border: 1, borderColor: "divider", borderRadius: "var(--k-shape-large)" }) }}
            >
              <Typography variant="body2" color="text.secondary" aria-hidden sx={{ minInlineSize: "2ch", textAlign: "end", ...(single ? {} : { pt: 0.5 }) }}>
                {n}
              </Typography>
              <Stack sx={{ flex: 1, minInlineSize: 0, ...(single ? {} : { display: "grid", gap: 1.5, gridTemplateColumns: { xs: "minmax(0, 1fr)", sm: "repeat(auto-fit, minmax(12rem, 1fr))" } }) }}>
                {kind.fields.map((field) => {
                  const name = `${key}.${field.key}`;
                  const ids = { label: `${own}-${row.id}-${field.key}`, hint: `${own}-${row.id}-${field.key}-hint` };
                  const hint = settingHint(t, name);
                  return (
                    <Box key={field.key} sx={{ minInlineSize: 0 }}>
                      {single ? (
                        <VisuallyHidden id={ids.label}>{t("setting.rows.field", { name: settingName(t, name, field.key), n })}</VisuallyHidden>
                      ) : (
                        <Typography id={ids.label} variant="caption" color="text.secondary" component="div" sx={{ fontWeight: 600, mb: 0.5 }}>
                          {settingName(t, name, field.key)}
                        </Typography>
                      )}
                      <SettingControl
                        setting={{ key: name, kind: field.kind, summary: field.key }}
                        value={row[field.key] ?? ""}
                        onChange={(next) => onChange(rows.map((one) => (one.id === row.id ? { ...one, [field.key]: next } : one)))}
                        disabled={disabled}
                        labelledBy={ids.label}
                        describedBy={hint ? ids.hint : ids.label}
                        invalid={false}
                        installed={installed}
                        scope={scope}
                        lines
                      />
                      {hint && !single ? (
                        <Typography id={ids.hint} variant="caption" color="text.secondary" component="div" sx={{ mt: 0.25 }}>
                          {hint}
                        </Typography>
                      ) : null}
                    </Box>
                  );
                })}
              </Stack>
              <Stack direction="row">
                <OrderButtons
                  index={at}
                  count={rows.length}
                  disabled={disabled}
                  onMove={(by) => onChange(moved(rows, at, by))}
                  labels={{ up: t("setting.rows.up"), down: t("setting.rows.down") }}
                  names={{ up: t("setting.rows.up.of", { n }), down: t("setting.rows.down.of", { n }) }}
                />
                <Tooltip title={t("setting.rows.delete")}>
                  <span>
                    <IconButton size="small" disabled={disabled} aria-label={t("setting.rows.delete.of", { n })} onClick={() => onChange(rows.filter((one) => one.id !== row.id))}>
                      <Icon name="delete" size="small" />
                    </IconButton>
                  </span>
                </Tooltip>
              </Stack>
            </Box>
          );
        })}
      </Box>
      <Button variant="outlined" icon="add" disabled={disabled || full} onClick={add}>
        {t("setting.rows.add")}
      </Button>
    </Stack>
  );
}
