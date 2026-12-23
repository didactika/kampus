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
import { useMemo, useState } from "react";

import { Button, ChangesBar, MultiSelectField, SectionCard, SelectField, type SelectOption } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { Me } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import type { CatalogueItem } from "../../courses/catalogue";
import { useCourseSearch } from "../../courses/useCourseSearch";
import { useLeaveGuard } from "../../shell/LeaveGuard";
import { useAction } from "../../shell/useAction";
import { useDraft } from "../../shell/useDraft";
import { useRead } from "../../shell/useRead";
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
  /** The categories of the campus, by their scopes: places a template reaches, and where a role may be held. */
  readonly categories: readonly SelectOption[];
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

/** What a template reaches of a course: the scope it is. */
const scopeOf = (course: CatalogueItem) => course.scope;

/** The groups and the group sets of a course, as options; none of those the person may not see. */
async function groupsOf(course: string): Promise<{ readonly groups: readonly SelectOption[]; readonly sets: readonly SelectOption[] }> {
  const read = (what: string) =>
    browserApi<{ readonly id: string; readonly name: string }[]>(`/courses/courses/${course}/${what}`)
      .then((list) => list.map((one) => ({ value: one.id, label: one.name })))
      .catch(() => []);
  const [groups, sets] = await Promise.all([read("groups"), read("group-sets")]);
  return { groups, sets };
}

/** `<AudienceEditor campus={campus} template={template} personal roles={…} categories={…} … />` */
export function AudienceEditor({ campus, template, personal, roles, categories, systemGroups }: AudienceEditorProps) {
  const { t } = useI18n();
  const { busy, run } = useAction({ refresh: true, words: { "422": t("admin.templates.audience.invalid") } });
  const kept = useMemo(() => draftOf(template), [template]);
  const { draft, change: setDraft, dirty, discard, settle } = useDraft<Draft>(kept);
  const guard = useLeaveGuard(dirty);
  const [person, setPerson] = useState<Me | null>(null);
  const [role, setRole] = useState("");
  const [within, setWithin] = useState("");
  const [course, setCourse] = useState<SelectOption | null>(null);
  const [found, setFound] = useState<readonly SelectOption[]>([]);
  const { data: inCourse } = useRead(course ? course.value : null, groupsOf);
  // The places the template already reaches carry their names; any other course is found as the person looks for it.
  const known = useMemo(() => {
    const own = new Set(categories.map((one) => one.value));
    return [...categories, ...template.audiences.places.filter((place) => !own.has(place.id)).map((place) => ({ value: place.id, label: place.label, group: place.detail ?? undefined })), ...found];
  }, [categories, template, found]);
  const places = useCourseSearch({ campus, chosen: draft.places, known, valueFor: scopeOf });
  const courses = useCourseSearch(useMemo(() => ({ campus, chosen: course ? [course.value] : [], known: course ? [course] : [] }), [campus, course]));
  const roleName = (id: string) => roles.find((r) => r.id === id)?.name ?? t("tracking.unknown");
  const placeName = (id: string | null) => (id ? (categories.find((c) => c.value === id)?.label ?? places.options.find((p) => p.value === id)?.label ?? t("tracking.unknown")) : t("admin.templates.audience.anywhere"));
  const courseName = course?.label ?? "";

  const save = () =>
    run(
      async () => {
        await browserApi(`/customise/templates/${template.id}/audiences`, {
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
        settle(draft);
      },
      { done: t("admin.templates.audience.saved") },
    );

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
        <MultiSelectField label={t("admin.templates.audience.places.field")} width="long" {...places} value={draft.places} onChange={(value) => {
            // A course chosen is offered with its name from then on, whatever is searched next.
            setFound((names) => [...names, ...places.options.filter((one) => value.includes(one.value) && !known.some((k) => k.value === one.value))]);
            setDraft({ ...draft, places: value });
          }} placeholder={t("tracking.prerequisites.search")} noMatch={t("tracking.prerequisites.none.found")} />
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
              <SelectField label={t("admin.templates.audience.course")} width="long" value={course?.value ?? ""} onChange={(value) => setCourse(courses.options.find((one) => one.value === value) ?? null)} {...courses} searchPlaceholder={t("tracking.prerequisites.search")} noMatch={t("tracking.prerequisites.none.found")} />
              {course && inCourse ? (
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
      <ChangesBar open={dirty} label={t("admin.templates.tab.audience")} message={t("changes.unsaved")} saveLabel={t("admin.templates.save")} discardLabel={t("changes.discard")} busy={busy} onSave={() => void save()} onDiscard={discard} />
      {guard}
    </Stack>
  );
}
