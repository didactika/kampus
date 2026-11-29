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
 * Whom or what a page template reaches. A home template reaches people picked one by one, the holders of a role
 * anywhere in the campus or within a category, the people with a role in a place, the members of groups and group sets
 * of courses and of system groups; a template of the page of courses reaches the courses under its places.
 */

import Chip from "@mui/material/Chip";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useEffect, useState } from "react";

import { Button, ChangesBar, MultiSelectField, SectionCard, SelectField, type SelectOption, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import type { Me } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { AccountPicker } from "../roles/AccountPicker";
import type { AudienceLabel, RoleAudience, TemplateView } from "./types";

/** The props of `AudienceEditor`. */
export interface AudienceEditorProps {
  readonly campus: string;
  readonly template: TemplateView;
  /** Whether the template arranges a personal page, whose audience is people. */
  readonly personal: boolean;
  /** The roles of the campus that may be held in its courses or above. */
  readonly roles: readonly { readonly id: string; readonly name: string }[];
  /** The places a template may reach: the categories and the courses of the campus, by their scopes. */
  readonly places: readonly SelectOption[];
  /** The categories of the campus, by their scopes, where a role may be held. */
  readonly categories: readonly SelectOption[];
  /** The courses of the campus, whose groups and group sets may be chosen. */
  readonly courses: readonly SelectOption[];
  readonly systemGroups: readonly SelectOption[];
}

/** What a template reaches, as chosen. */
interface Draft {
  readonly accounts: readonly AudienceLabel[];
  readonly roles: readonly RoleAudience[];
  readonly places: readonly string[];
  readonly groups: readonly AudienceLabel[];
  readonly groupSets: readonly AudienceLabel[];
  readonly systemGroups: readonly string[];
}

/** The audience of a template as the editor holds it. */
function draftOf(template: TemplateView): Draft {
  return {
    accounts: template.audiences.accounts,
    roles: template.audiences.roles,
    places: template.audiences.places.map((p) => p.id),
    groups: template.audiences.groups,
    groupSets: template.audiences.group_sets,
    systemGroups: template.audiences.system_groups.map((g) => g.id),
  };
}

/** A comparable form of an audience. */
const keyOf = (d: Draft) =>
  JSON.stringify([d.accounts.map((a) => a.id).sort(), d.roles.map((r) => `${r.role}:${r.within ?? ""}`).sort(), [...d.places].sort(), d.groups.map((g) => g.id).sort(), d.groupSets.map((g) => g.id).sort(), [...d.systemGroups].sort()]);

/** `<AudienceEditor campus={campus} template={template} personal roles={…} places={…} … />` */
export function AudienceEditor({ campus, template, personal, roles, places, categories, courses, systemGroups }: AudienceEditorProps) {
  const { t } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [base, setBase] = useState<Draft>(() => draftOf(template));
  const [draft, setDraft] = useState<Draft>(base);
  const [person, setPerson] = useState<Me | null>(null);
  const [role, setRole] = useState("");
  const [within, setWithin] = useState("");
  const [course, setCourse] = useState("");
  const [inCourse, setInCourse] = useState<{ readonly groups: readonly SelectOption[]; readonly sets: readonly SelectOption[] }>({ groups: [], sets: [] });
  const [busy, setBusy] = useState(false);
  const dirty = keyOf(draft) !== keyOf(base);
  const roleName = (id: string) => roles.find((r) => r.id === id)?.name ?? t("tracking.unknown");
  const placeName = (id: string | null) => (id ? (categories.find((c) => c.value === id)?.label ?? places.find((p) => p.value === id)?.label ?? t("tracking.unknown")) : t("admin.templates.audience.anywhere"));
  const courseName = courses.find((c) => c.value === course)?.label ?? "";

  // The groups and group sets of the course chosen, to add to the audience.
  useEffect(() => {
    if (!course) return undefined;
    let current = true;
    Promise.all([
      browserApi<{ readonly id: string; readonly name: string }[]>(`/courses/courses/${course}/groups`).catch(() => []),
      browserApi<{ readonly id: string; readonly name: string }[]>(`/courses/courses/${course}/group-sets`).catch(() => []),
    ]).then(([groups, sets]) => current && setInCourse({ groups: groups.map((g) => ({ value: g.id, label: g.name })), sets: sets.map((s) => ({ value: s.id, label: s.name })) }));
    return () => {
      current = false;
    };
  }, [course]);

  async function save() {
    setBusy(true);
    try {
      const saved = await browserApi<TemplateView>(`/customise/templates/${template.id}/audiences`, {
        method: "PUT",
        body: {
          accounts: draft.accounts.map((a) => a.id),
          roles: draft.roles.map((r) => ({ role: r.role, within: r.within })),
          places: draft.places,
          groups: draft.groups.map((g) => g.id),
          group_sets: draft.groupSets.map((g) => g.id),
          system_groups: draft.systemGroups,
        },
      });
      const next = draftOf(saved);
      setBase(next);
      setDraft(next);
      toast(t("admin.templates.audience.saved"), "success");
      router.refresh();
    } catch (error) {
      toast(error instanceof ApiError && error.status === 422 ? t("admin.templates.audience.invalid") : t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  /** Puts a labelled item in a list once. */
  const added = (list: readonly AudienceLabel[], item: AudienceLabel) => (list.some((x) => x.id === item.id) ? list : [...list, item]);

  const chips = (items: readonly AudienceLabel[], remove: (id: string) => void) =>
    items.length ? (
      <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1 }}>
        {items.map((item) => (
          <Chip key={item.id} label={item.detail ? `${item.label} · ${item.detail}` : item.label} onDelete={() => remove(item.id)} />
        ))}
      </Stack>
    ) : (
      <Typography variant="body2" color="text.secondary">
        {t("admin.templates.audience.empty")}
      </Typography>
    );

  return (
    <Stack spacing={2.5} sx={{ pb: 10 }}>
      <SectionCard icon="category" title={t(personal ? "admin.templates.audience.places" : "admin.templates.audience.courses")} lead={t(personal ? "admin.templates.audience.places.lead" : "admin.templates.audience.courses.lead")}>
        <MultiSelectField label={t("admin.templates.audience.places.field")} width="long" options={places} value={draft.places} onChange={(value) => setDraft({ ...draft, places: value })} placeholder={t("tracking.prerequisites.search")} noMatch={t("tracking.prerequisites.none.found")} />
      </SectionCard>
      {personal ? (
        <>
          <SectionCard icon="person" title={t("admin.templates.audience.people")} lead={t("admin.templates.audience.people.lead")}>
            <Stack spacing={1.5}>
              {chips(draft.accounts, (id) => setDraft({ ...draft, accounts: draft.accounts.filter((a) => a.id !== id) }))}
              <AccountPicker campus={campus} value={person} onChange={setPerson} />
              <Stack direction="row">
                <Button
                  variant="outlined"
                  icon="person_add"
                  disabled={!person}
                  onClick={() => {
                    if (!person) return;
                    setDraft({ ...draft, accounts: added(draft.accounts, { id: person.id, label: person.username ?? person.email ?? person.id, detail: person.username ? (person.email ?? null) : null }) });
                    setPerson(null);
                  }}
                >
                  {t("admin.templates.audience.people.add")}
                </Button>
              </Stack>
            </Stack>
          </SectionCard>
          <SectionCard icon="shield_person" title={t("admin.templates.audience.roles")} lead={t("admin.templates.audience.roles.lead")}>
            <Stack spacing={1.5}>
              {chips(
                draft.roles.map((r) => ({ id: `${r.role}:${r.within ?? ""}`, label: roleName(r.role), detail: placeName(r.within) })),
                (id) => setDraft({ ...draft, roles: draft.roles.filter((r) => `${r.role}:${r.within ?? ""}` !== id) }),
              )}
              <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5} sx={{ alignItems: { sm: "flex-end" } }}>
                <SelectField label={t("admin.templates.audience.role")} width="medium" value={role} onChange={setRole} options={[{ value: "", label: t("tracking.field.choose") }, ...roles.map((r) => ({ value: r.id, label: r.name }))]} />
                <SelectField label={t("admin.templates.audience.within")} width="medium" value={within} onChange={setWithin} options={[{ value: "", label: t("admin.templates.audience.anywhere") }, ...categories]} searchPlaceholder={t("tracking.prerequisites.search")} noMatch={t("tracking.prerequisites.none.found")} />
                <Button
                  variant="outlined"
                  icon="add"
                  disabled={!role}
                  onClick={() => {
                    const next = { role, within: within || null };
                    if (!draft.roles.some((r) => r.role === next.role && r.within === next.within)) setDraft({ ...draft, roles: [...draft.roles, next] });
                    setRole("");
                  }}
                >
                  {t("admin.templates.audience.roles.add")}
                </Button>
              </Stack>
            </Stack>
          </SectionCard>
          <SectionCard icon="workspaces" title={t("admin.templates.audience.groups")} lead={t("admin.templates.audience.groups.lead")}>
            <Stack spacing={1.5}>
              {chips([...draft.groups, ...draft.groupSets], (id) => setDraft({ ...draft, groups: draft.groups.filter((g) => g.id !== id), groupSets: draft.groupSets.filter((g) => g.id !== id) }))}
              <SelectField label={t("admin.templates.audience.course")} width="long" value={course} onChange={setCourse} options={[{ value: "", label: t("tracking.field.choose") }, ...courses]} searchPlaceholder={t("tracking.prerequisites.search")} noMatch={t("tracking.prerequisites.none.found")} />
              {course ? (
                <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1 }}>
                  {inCourse.groups.map((g) => (
                    <Chip key={g.value} icon={undefined} variant="outlined" label={g.label} onClick={() => setDraft({ ...draft, groups: added(draft.groups, { id: g.value, label: g.label, detail: courseName }) })} />
                  ))}
                  {inCourse.sets.map((s) => (
                    <Chip key={s.value} variant="outlined" color="primary" label={t("admin.templates.audience.set", { name: s.label })} onClick={() => setDraft({ ...draft, groupSets: added(draft.groupSets, { id: s.value, label: s.label, detail: courseName }) })} />
                  ))}
                  {!inCourse.groups.length && !inCourse.sets.length ? (
                    <Typography variant="body2" color="text.secondary">
                      {t("admin.templates.audience.groups.none")}
                    </Typography>
                  ) : null}
                </Stack>
              ) : null}
            </Stack>
          </SectionCard>
          <SectionCard icon="diversity_3" title={t("admin.templates.audience.system")} lead={t("admin.templates.audience.system.lead")}>
            <MultiSelectField label={t("admin.templates.audience.system.field")} width="long" options={systemGroups} value={draft.systemGroups} onChange={(value) => setDraft({ ...draft, systemGroups: value })} noMatch={t("tracking.prerequisites.none.found")} />
          </SectionCard>
        </>
      ) : null}
      <ChangesBar open={dirty} label={t("admin.templates.tab.audience")} message={t("changes.unsaved")} saveLabel={t("admin.templates.save")} discardLabel={t("changes.discard")} busy={busy} onSave={() => void save()} onDiscard={() => setDraft(base)} />
    </Stack>
  );
}
