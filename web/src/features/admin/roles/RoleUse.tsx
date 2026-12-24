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

/** What a role is called, where it is assigned and which roles it may act on, as fields of the draft of the role. */

import Stack from "@mui/material/Stack";

import { MultiSelectField, SectionCard, TextField } from "@kampus/ui";

import type { RoleView } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { DEALINGS, PLACES, type RoleDraft, rolesIn } from "./role-draft";
import { roleName } from "./words";

/** The props of `RoleUse`. */
export interface RoleUseProps {
  readonly role: RoleView;
  /** The roles of the campus, this one among them. */
  readonly roles: readonly RoleView[];
  readonly draft: RoleDraft;
  readonly onChange: (draft: RoleDraft) => void;
  /** What is wrong with each field the API refused. */
  readonly problems: Readonly<Record<string, string>>;
}

/** `<RoleUse role={role} roles={roles} draft={draft} onChange={setDraft} problems={problems} />` */
export function RoleUse({ role, roles, draft, onChange, problems }: RoleUseProps) {
  const { t } = useI18n();
  const places = [...PLACES, ...role.kinds.filter((kind) => !(PLACES as readonly string[]).includes(kind))];
  const options = roles.map((one) => ({ value: one.id, label: roleName(t, one) })).sort((a, b) => a.label.localeCompare(b.label));
  return (
    <SectionCard title={t("admin.roles.use")} lead={t("admin.roles.use.lead")}>
      <Stack spacing={2.5}>
        <TextField
          label={t("admin.roles.name")}
          hint={role.standard ? t("admin.roles.name.standard") : t("admin.roles.name.hint")}
          width="medium"
          required
          value={draft.name ?? roleName(t, role)}
          error={problems["short_name"]}
          onChange={(event) => onChange({ ...draft, name: event.target.value })}
        />
        <MultiSelectField
          label={t("admin.roles.places")}
          hint={t("admin.roles.places.hint")}
          required
          value={draft.kinds ?? role.kinds}
          options={places.map((kind) => ({ value: kind, label: t(`admin.roles.place.${kind}`) }))}
          error={problems["kinds"]}
          onChange={(kinds) => onChange({ ...draft, kinds })}
          noMatch={t("admin.roles.none.match")}
        />
        {DEALINGS.map((dealing) => (
          <MultiSelectField
            key={dealing}
            label={t(`admin.roles.may.${dealing}`)}
            hint={t(`admin.roles.may.${dealing}.hint`)}
            value={rolesIn(role, draft, dealing)}
            options={options}
            onChange={(chosen) => onChange({ ...draft, allowances: { ...draft.allowances, [dealing]: chosen } })}
            placeholder={t("admin.roles.may.none")}
            noMatch={t("admin.roles.none.match")}
          />
        ))}
      </Stack>
    </SectionCard>
  );
}
