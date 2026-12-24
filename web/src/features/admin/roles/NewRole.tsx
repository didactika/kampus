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

/** A new role of the campus, made from one of the templates the campus has roles of, and where it is assigned. */

import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, MultiSelectField, SelectField, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { RoleView } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import { PLACES } from "./role-draft";
import { roleName } from "./words";

/** `<NewRole campus={campus} roles={roles} />`: a button that opens the form; the role made opens in its page. */
export function NewRole({ campus, roles }: { readonly campus: string; readonly roles: readonly RoleView[] }) {
  const { t } = useI18n();
  const router = useRouter();
  const { busy, run, problems, forget } = useAction({ words: { "access.role_name_taken": t("admin.roles.name.taken") } });
  const templates = roles.filter((role) => role.standard);
  const first = templates.find((role) => role.template === "teacher") ?? templates[0];
  const [open, setOpen] = useState(false);
  const [draft, setDraft] = useState({ name: "", template: first?.template ?? "", kinds: first?.kinds ?? [] });

  const from = (template: string) => setDraft({ ...draft, template, kinds: templates.find((role) => role.template === template)?.kinds ?? draft.kinds });
  const create = () =>
    run(
      async () => {
        const role = await browserApi<RoleView>(`/access/scopes/${campus}/roles`, { method: "POST", body: { short_name: draft.name.trim(), template: draft.template, kinds: draft.kinds } });
        setOpen(false);
        router.push(`/admin/roles/${role.id}`);
      },
      { done: t("admin.roles.created") },
    );
  return (
    <>
      <Button variant="filled" icon="add" disabled={!first} onClick={() => setOpen(true)}>
        {t("admin.roles.new")}
      </Button>
      <FormDialog
        open={open}
        title={t("admin.roles.new")}
        lead={t("admin.roles.new.lead")}
        submit={t("admin.roles.create")}
        busy={busy}
        ready={Boolean(draft.name.trim() && draft.template && draft.kinds.length)}
        onSubmit={() => void create()}
        onClose={() => setOpen(false)}
      >
        <TextField
          label={t("admin.roles.name")}
          hint={t("admin.roles.name.hint")}
          required
          value={draft.name}
          error={problems["short_name"]}
          onChange={(event) => {
            forget("short_name");
            setDraft({ ...draft, name: event.target.value });
          }}
        />
        <SelectField label={t("admin.roles.template")} hint={t("admin.roles.template.hint")} value={draft.template} onChange={from} options={templates.map((role) => ({ value: role.template, label: roleName(t, role) }))} />
        <MultiSelectField
          label={t("admin.roles.places")}
          hint={t("admin.roles.places.hint")}
          required
          value={draft.kinds}
          options={PLACES.map((kind) => ({ value: kind, label: t(`admin.roles.place.${kind}`) }))}
          onChange={(kinds) => setDraft({ ...draft, kinds: kinds as RoleView["kinds"] })}
          noMatch={t("admin.roles.none.match")}
        />
      </FormDialog>
    </>
  );
}
