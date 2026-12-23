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

/**
 * The system groups of the campus: each with its name, how its members are chosen and how many it holds, opening its
 * page; a group is created in a dialog, by hand or by a rule over the profiles of the campus.
 */

import FormControlLabel from "@mui/material/FormControlLabel";
import Radio from "@mui/material/Radio";
import RadioGroup from "@mui/material/RadioGroup";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, RowList, Row, SectionCard, SelectField, StatusBadge, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { PageHeader } from "../../shell/PageHeader";
import { useAction } from "../../shell/useAction";
import { codeOf } from "../code";
import { RULE_FIELDS, type GroupView, ruleOf, ruleText } from "./words";

/** `<GroupsList campus={campus} groups={groups} />` */
export function GroupsList({ campus, groups }: { readonly campus: string; readonly groups: readonly GroupView[] }) {
  const { t, number } = useI18n();
  const router = useRouter();
  const { busy, run, problems, forget } = useAction({ words: { "409": t("admin.groups.exists") }, otherwise: t("admin.groups.failed") });
  const empty = { name: "", code: "", by: "hand" as "hand" | "rule", field: "language_code" as (typeof RULE_FIELDS)[number], equals: "" };
  const [draft, setDraft] = useState(empty);
  const [open, setOpen] = useState(false);

  const create = () =>
    run(
      async () => {
        const rule = draft.by === "rule" ? { field: draft.field, equals: draft.equals.trim() } : null;
        const made = await browserApi<{ readonly id: string }>(`/users/scopes/${campus}/system-groups`, { method: "POST", body: { name: draft.name.trim(), code: draft.code.trim() || codeOf(draft.name), rule } });
        setOpen(false);
        setDraft(empty);
        router.push(`/admin/people/groups/${made.id}`);
      },
      { done: t("admin.groups.created") },
    );

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={t("admin.page.groups")}
        lead={t("admin.page.groups.lead")}
        actions={
          <Button variant="filled" icon="add" onClick={() => setOpen(true)}>
            {t("admin.groups.create")}
          </Button>
        }
      />
      <SectionCard title={t("admin.groups.list")}>
        {groups.length ? (
          <RowList label={t("admin.groups.list")}>
            {groups.map((group) => {
              const rule = ruleOf(group.kind);
              return (
                <Row
                  key={group.id}
                  icon={rule ? "rule" : "group"}
                  title={
                    <Link href={`/admin/people/groups/${group.id}`} style={{ color: "inherit" }}>
                      {group.name}
                    </Link>
                  }
                  meta={
                    <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
                      <span>{group.code}</span>
                      <span>{t("admin.groups.members.count", { n: group.members ?? 0, count: number(group.members ?? 0) })}</span>
                      {rule ? <StatusBadge label={ruleText(t, rule)} tone="info" /> : null}
                    </Stack>
                  }
                />
              );
            })}
          </RowList>
        ) : (
          <Typography color="text.secondary">{t("admin.groups.none")}</Typography>
        )}
      </SectionCard>
      <FormDialog open={open} title={t("admin.groups.create")} submit={t("admin.groups.create")} icon="add" busy={busy} ready={Boolean(draft.name.trim() && (draft.by === "hand" || draft.equals.trim()))} onSubmit={() => void create()} onClose={() => setOpen(false)}>
        <TextField label={t("admin.groups.name")} required autoFocus width="long" value={draft.name} error={problems["name"]} onChange={(event) => (forget("name"), setDraft({ ...draft, name: event.target.value }))} />
        <TextField label={t("admin.groups.code")} hint={t("admin.groups.code.hint")} width="medium" value={draft.code} placeholder={codeOf(draft.name)} error={problems["code"]} onChange={(event) => (forget("code"), setDraft({ ...draft, code: event.target.value }))} />
        <RadioGroup value={draft.by} onChange={(event) => setDraft({ ...draft, by: event.target.value as "hand" | "rule" })} aria-label={t("admin.groups.by")}>
          <FormControlLabel value="hand" control={<Radio />} label={t("admin.groups.by.hand")} />
          <FormControlLabel value="rule" control={<Radio />} label={t("admin.groups.by.rule")} />
        </RadioGroup>
        {draft.by === "rule" ? (
          <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5}>
            <SelectField
              label={t("admin.groups.field")}
              width="medium"
              value={draft.field}
              onChange={(field) => setDraft({ ...draft, field: field as (typeof RULE_FIELDS)[number] })}
              options={RULE_FIELDS.map((field) => ({ value: field, label: t(`admin.groups.field.${field}`) }))}
            />
            <TextField label={t("admin.groups.equals")} width="medium" value={draft.equals} onChange={(event) => setDraft({ ...draft, equals: event.target.value })} />
          </Stack>
        ) : null}
      </FormDialog>
    </Stack>
  );
}
