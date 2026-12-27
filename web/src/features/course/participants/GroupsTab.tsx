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
 * The groups of a course with their members, and the sets that gather them: either is created, changed and deleted, a
 * participant joins a group by dragging them onto it or choosing them, a member added by hand is taken out, and a group
 * goes in or out of a set.
 */

import Box from "@mui/material/Box";
import Chip from "@mui/material/Chip";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, ConfirmDialog, Icon, SectionCard, SelectField, TextField } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { ItemMenu } from "../../shell/ItemMenu";
import { useAction } from "../../shell/useAction";
import { type Served, usePagedRead } from "../../lists/usePagedRead";
import { useSettled } from "../../shell/useRead";
import { GroupDialog } from "./GroupDialog";
import { MembersDialog } from "./MembersDialog";
import { EVERYONE, type GroupSetView, type GroupView, once, peopleAddress, type PeoplePage } from "./types";

/** The kind of what a participant carries when dragged. */
const DRAGGED = "application/x-kampus-participant";

/** How many members a group shows until the others are asked for. */
const SHOWN = 30;

/** What something is being done with: a group or a set there is, by its id, or a new one. */
interface Asked {
  readonly kind: "group" | "set";
  readonly id?: string;
}

/** `<GroupsTab course={id} groups={groups} sets={sets} people={{ address, page }} />` */
export function GroupsTab({ course, groups, sets, people: served }: { readonly course: string; readonly groups: readonly GroupView[]; readonly sets: readonly GroupSetView[]; readonly people: Served<PeoplePage> }) {
  const { t } = useI18n();
  const { busy, run } = useAction({ refresh: true, words: { "courses.member_owned": t("participants.groups.member.owned"), "courses.group_in_use": t("participants.groups.used") }, stale: t("participants.groups.stale"), otherwise: t("participants.groups.failed") });
  const [naming, setNaming] = useState<Asked | null>(null);
  const [deleting, setDeleting] = useState<Asked | null>(null);
  const [over, setOver] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [adding, setAdding] = useState<string | null>(null);
  const [whole, setWhole] = useState<ReadonlySet<string>>(new Set());
  const { page, pager } = usePagedRead(peopleAddress(course, { ...EVERYONE, q: useSettled(query) }), served);
  const people = once(page.items);

  const act = (change: () => Promise<unknown>, done: string) => run(change, { done });
  const taken = (name: string) => ({ deleteIcon: <Icon name="close" size="small" label={t("list.remove.of", { name })} /> });

  const find = (asked: Asked | null) => (asked?.kind === "set" ? sets : groups).find((one) => one.id === asked?.id);
  const doomed = find(deleting);
  const drop = async () => {
    if (!deleting || !doomed) return;
    const group = deleting.kind === "group" ? groups.find((one) => one.id === doomed.id) : undefined;
    await act(
      () => (group ? browserApi(`/courses/groups/${group.id}`, { method: "DELETE", headers: versioned(group.version) }) : browserApi(`/courses/group-sets/${doomed.id}`, { method: "DELETE" })),
      t(group ? "participants.groups.deleted" : "participants.sets.deleted"),
    );
    setDeleting(null);
  };
  const menuOf = (kind: Asked["kind"], { id, name }: { readonly id: string; readonly name: string }) => (
    <ItemMenu
      label={t("builder.actions.of", { name })}
      disabled={busy}
      actions={[
        { label: t(kind === "group" ? "participants.groups.edit" : "participants.sets.edit"), icon: "edit", onSelect: () => setNaming({ kind, id }) },
        { label: t(kind === "group" ? "participants.groups.delete" : "participants.sets.delete"), icon: "delete", danger: true, onSelect: () => setDeleting({ kind, id }) },
      ]}
    />
  );

  const join = (group: GroupView, accounts: readonly string[]) => {
    const inside = new Set(group.members.map((m) => m.account));
    const others = accounts.filter((account) => !inside.has(account));
    if (!others.length) return;
    void act(async () => {
      for (const account of others) await browserApi(`/courses/groups/${group.id}/members`, { method: "POST", body: { account } });
    }, t("participants.groups.joined"));
  };

  return (
    <Stack spacing={2.5}>
      <Stack direction="row" useFlexGap spacing={1} sx={{ flexWrap: "wrap" }}>
        <Button variant="filled" icon="group_add" onClick={() => setNaming({ kind: "group" })}>
          {t("participants.groups.add")}
        </Button>
        <Button variant="outlined" icon="workspaces" onClick={() => setNaming({ kind: "set" })}>
          {t("participants.sets.add")}
        </Button>
      </Stack>
      <Box sx={{ display: "grid", gap: 2.5, gridTemplateColumns: { xs: "minmax(0, 1fr)", lg: "260px minmax(0, 1fr)" }, alignItems: "start" }}>
        <SectionCard title={t("participants.groups.people")} lead={t("participants.groups.people.lead")}>
          <TextField label={t("participants.search")} type="search" value={query} onChange={(event) => setQuery(event.target.value)} />
          <Stack spacing={0.75} component="ul" aria-label={t("participants.groups.people")} sx={{ listStyle: "none", m: 0, mt: 2, p: 0 }}>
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
          {people.length ? pager : <Typography color="text.secondary">{page.people ? t("participants.none.found") : t("participants.none")}</Typography>}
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
                if (account) join(group, [account]);
              }}
              sx={{ borderRadius: "var(--k-shape-large)", outline: over === group.id ? 2 : 0, outlineStyle: "dashed", outlineColor: "primary.main" }}
            >
              <SectionCard title={group.name} lead={t("participants.groups.members", { n: new Set(group.members.map((m) => m.account)).size })} actions={menuOf("group", group)}>
                <Stack spacing={1.5}>
                  {group.description ? <Typography sx={{ overflowWrap: "anywhere", whiteSpace: "pre-line" }}>{group.description}</Typography> : null}
                  {group.visibility === "everyone" ? null : (
                    <Typography variant="body2" color="text.secondary">
                      {t("participants.groups.seen", { who: t(`participants.groups.visibility.${group.visibility}`) })}
                    </Typography>
                  )}
                  <Stack direction="row" useFlexGap spacing={1} sx={{ flexWrap: "wrap" }} role="group" aria-label={t("participants.groups.members.of", { name: group.name })}>
                    {(whole.has(group.id) ? group.members : group.members.slice(0, SHOWN)).map((member) => (
                      <Chip
                        key={`${member.account}-${member.origin.kind === "module" ? member.origin.module : ""}`}
                        label={member.name}
                        {...taken(member.name)}
                        onDelete={member.origin.kind === "manual" ? () => void act(() => browserApi(`/courses/groups/${group.id}/members/${member.account}`, { method: "DELETE" }), t("participants.groups.left")) : undefined}
                      />
                    ))}
                    {group.members.length ? null : <Typography variant="body2" color="text.secondary">{t("participants.groups.empty")}</Typography>}
                  </Stack>
                  <Stack direction="row" useFlexGap spacing={1} sx={{ flexWrap: "wrap" }}>
                    <Button variant="tonal" size="small" icon="person_add" aria-label={t("participants.groups.add.to", { name: group.name })} onClick={() => setAdding(group.id)}>
                      {t("participants.groups.add.people")}
                    </Button>
                    {group.members.length > SHOWN && !whole.has(group.id) ? (
                      <Button variant="text" size="small" icon="keyboard_arrow_down" onClick={() => setWhole(new Set([...whole, group.id]))}>
                        {t("participants.groups.whole", { n: group.members.length })}
                      </Button>
                    ) : null}
                  </Stack>
                </Stack>
              </SectionCard>
            </Box>
          ))}
          {groups.length ? null : <Typography color="text.secondary">{t("participants.groups.none")}</Typography>}
          {sets.map((set) => (
            <SectionCard key={set.id} icon="workspaces" title={set.name} lead={t("participants.sets.lead")} actions={menuOf("set", set)}>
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
      <MembersDialog course={course} group={groups.find((group) => group.id === adding) ?? null} busy={busy} onAdd={join} onClose={() => setAdding(null)} />
      {naming ? (
        <GroupDialog
          key={naming.id ?? naming.kind}
          course={course}
          named={naming.kind === "set" ? { kind: "set", one: sets.find((one) => one.id === naming.id) } : { kind: "group", one: groups.find((one) => one.id === naming.id) }}
          onClose={() => setNaming(null)}
        />
      ) : null}
      {deleting && doomed ? (
        <ConfirmDialog
          open
          title={t(deleting.kind === "set" ? "participants.sets.delete" : "participants.groups.delete")}
          confirmLabel={t(deleting.kind === "set" ? "participants.sets.delete" : "participants.groups.delete")}
          cancelLabel={t("action.cancel")}
          busy={busy}
          onClose={() => setDeleting(null)}
          onConfirm={() => void drop()}
        >
          {t(deleting.kind === "set" ? "participants.sets.delete.lead" : "participants.groups.delete.lead", { name: doomed.name })}
        </ConfirmDialog>
      ) : null}
    </Stack>
  );
}
