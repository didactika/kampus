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
 * The groups of a course with their members, and the sets that gather them: a group is created, a participant joins
 * it by dragging them onto it or choosing them, a member added by hand is taken out, and a group goes in or out of a
 * set.
 */

import Box from "@mui/material/Box";
import Chip from "@mui/material/Chip";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, Icon, SectionCard, SelectField, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import type { GroupSetView, GroupView, ParticipantView } from "./types";

/** The kind of what a participant carries when dragged. */
const DRAGGED = "application/x-kampus-participant";

/** `<GroupsTab course={id} groups={groups} sets={sets} participants={list} />` */
export function GroupsTab({ course, groups, sets, participants }: { readonly course: string; readonly groups: readonly GroupView[]; readonly sets: readonly GroupSetView[]; readonly participants: readonly ParticipantView[] }) {
  const { t } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true, otherwise: t("participants.groups.failed") });
  const [creating, setCreating] = useState<"group" | "set" | null>(null);
  const [name, setName] = useState("");
  const [over, setOver] = useState<string | null>(null);
  const nameOf = new Map(participants.map((p) => [p.account, p.name]));
  const people = [...new Map(participants.map((p) => [p.account, p])).values()];

  const act = (change: () => Promise<unknown>, done: string) => run(change, { done });
  const taken = (name: string) => ({ deleteIcon: <Icon name="close" size="small" label={t("list.remove.of", { name })} /> });

  const join = (group: GroupView, account: string) =>
    group.members.some((m) => m.account === account) ? undefined : act(() => browserApi(`/courses/groups/${group.id}/members`, { method: "POST", body: { account } }), t("participants.groups.joined"));

  return (
    <Stack spacing={2.5}>
      <Stack direction="row" spacing={1}>
        <Button variant="filled" icon="group_add" onClick={() => setCreating("group")}>
          {t("participants.groups.add")}
        </Button>
        <Button variant="outlined" icon="workspaces" onClick={() => setCreating("set")}>
          {t("participants.sets.add")}
        </Button>
      </Stack>
      <Box sx={{ display: "grid", gap: 2.5, gridTemplateColumns: { xs: "minmax(0, 1fr)", lg: "260px minmax(0, 1fr)" }, alignItems: "start" }}>
        <SectionCard title={t("participants.groups.people")} lead={t("participants.groups.people.lead")}>
          <Stack spacing={0.75} component="ul" aria-label={t("participants.groups.people")} sx={{ listStyle: "none", m: 0, p: 0 }}>
            {people.map((p) => (
              <Box
                component="li"
                key={p.account}
                draggable
                onDragStart={(event) => {
                  event.dataTransfer.setData(DRAGGED, p.account);
                  event.dataTransfer.effectAllowed = "copy";
                }}
                sx={{ px: 1.25, py: 0.75, border: 1, borderColor: "divider", borderRadius: "var(--k-shape-borderRadius)", cursor: "grab", typography: "body2" }}
              >
                {p.name}
              </Box>
            ))}
          </Stack>
          {people.length ? null : <Typography color="text.secondary">{t("participants.none")}</Typography>}
        </SectionCard>
        <Stack spacing={2}>
          {groups.map((group) => (
            <Box
              key={group.id}
              onDragOver={(event) => {
                if (![...event.dataTransfer.types].includes(DRAGGED)) return;
                event.preventDefault();
                setOver(group.id);
              }}
              onDragLeave={() => setOver(null)}
              onDrop={(event) => {
                event.preventDefault();
                setOver(null);
                const account = event.dataTransfer.getData(DRAGGED);
                if (account) void join(group, account);
              }}
              sx={{ borderRadius: "var(--k-shape-large)", outline: over === group.id ? 2 : 0, outlineStyle: "dashed", outlineColor: "primary.main" }}
            >
              <SectionCard title={group.name} lead={t("participants.groups.members", { n: new Set(group.members.map((m) => m.account)).size })}>
                <Stack spacing={1.5}>
                  <Stack direction="row" useFlexGap spacing={1} sx={{ flexWrap: "wrap" }} role="group" aria-label={t("participants.groups.members.of", { name: group.name })}>
                    {group.members.map((member) => (
                      <Chip
                        key={`${member.account}-${member.origin.kind === "module" ? member.origin.module : ""}`}
                        label={nameOf.get(member.account) ?? member.account}
                        {...taken(nameOf.get(member.account) ?? member.account)}
                        onDelete={member.origin.kind === "manual" ? () => void act(() => browserApi(`/courses/groups/${group.id}/members/${member.account}`, { method: "DELETE" }), t("participants.groups.left")) : undefined}
                      />
                    ))}
                    {group.members.length ? null : <Typography variant="body2" color="text.secondary">{t("participants.groups.empty")}</Typography>}
                  </Stack>
                  <SelectField
                    label={t("participants.groups.add.person")}
                    width="medium"
                    value=""
                    onChange={(account) => account && void join(group, account)}
                    options={[{ value: "", label: t("conditions.choose"), disabled: true }, ...people.filter((p) => !group.members.some((m) => m.account === p.account)).map((p) => ({ value: p.account, label: p.name }))]}
                  />
                </Stack>
              </SectionCard>
            </Box>
          ))}
          {groups.length ? null : <Typography color="text.secondary">{t("participants.groups.none")}</Typography>}
          {sets.map((set) => (
            <SectionCard key={set.id} icon="workspaces" title={set.name} lead={t("participants.sets.lead")}>
              <Stack spacing={1.5}>
                <Stack direction="row" useFlexGap spacing={1} sx={{ flexWrap: "wrap" }}>
                  {set.groups.map((id) => (
                    <Chip key={id} label={groups.find((g) => g.id === id)?.name ?? id} {...taken(groups.find((g) => g.id === id)?.name ?? id)} onDelete={() => void act(() => browserApi(`/courses/group-sets/${set.id}/groups/${id}`, { method: "DELETE" }), t("participants.sets.out"))} />
                  ))}
                </Stack>
                <SelectField
                  label={t("participants.sets.add.group")}
                  width="medium"
                  value=""
                  onChange={(id) => id && void act(() => browserApi(`/courses/group-sets/${set.id}/groups/${id}`, { method: "PUT" }), t("participants.sets.in"))}
                  options={[{ value: "", label: t("conditions.choose"), disabled: true }, ...groups.filter((g) => !set.groups.includes(g.id)).map((g) => ({ value: g.id, label: g.name }))]}
                />
              </Stack>
            </SectionCard>
          ))}
        </Stack>
      </Box>
      <FormDialog
        open={creating !== null}
        title={creating === "set" ? t("participants.sets.add") : t("participants.groups.add")}
        submit={t("participants.groups.create")}
        icon="add"
        maxWidth="xs"
        busy={busy}
        ready={Boolean(name.trim())}
        onSubmit={() =>
          void act(
            async () => {
              await browserApi(`/courses/courses/${course}/${creating === "set" ? "group-sets" : "groups"}`, { method: "POST", body: { name: name.trim() } });
              setCreating(null);
              setName("");
            },
            creating === "set" ? t("participants.sets.added") : t("participants.groups.added"),
          )
        }
        onClose={() => setCreating(null)}
      >
        <TextField label={t("participants.groups.name")} required autoFocus value={name} error={problems["name"]} onChange={(event) => (forget("name"), setName(event.target.value))} />
      </FormDialog>
    </Stack>
  );
}
