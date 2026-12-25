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
 * The profile of the person: their names, how their name is shown, their language and their time zone. It is saved
 * as a whole against the version read, so a change made elsewhere meanwhile is never overwritten.
 */

import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import Grid from "@mui/material/Grid";
import Stack from "@mui/material/Stack";
import { useMemo, useState } from "react";

import { ChangesBar, SelectField, TextField } from "@kampus/ui";

import { browserApi, versioned } from "../../api/browser";
import type { Me, Profile } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { zoneChoices } from "../../i18n/moments";
import { useLeaveGuard } from "../shell/LeaveGuard";
import { useAction } from "../shell/useAction";
import { useDraft } from "../shell/useDraft";

/** The props of `ProfileForm`. */
export interface ProfileFormProps {
  readonly account: Me;
  readonly profile: Profile;
}

/** The fields of the profile the person changes. */
const FIELDS = ["given_name", "family_name", "display_name", "language_code", "time_zone"] as const;

/** A field of the profile. */
type Field = (typeof FIELDS)[number];

/** `<ProfileForm account={…} profile={…} />` */
export function ProfileForm({ account, profile }: ProfileFormProps) {
  const { t, languages, languageName } = useI18n();
  const saved = useMemo(() => Object.fromEntries(FIELDS.map((field) => [field, profile[field] ?? ""])) as Record<Field, string>, [profile]);
  const { draft, change, dirty, discard, settle } = useDraft(saved);
  const { busy, run, problems, forget } = useAction({ refresh: true, words: { "412": t("profile.conflict") } });
  const [stored, setStored] = useState(0);
  const zones = useMemo(() => zoneChoices(saved.time_zone), [saved.time_zone]);
  const guard = useLeaveGuard(dirty);
  const set = (field: Field) => (value: string) => {
    forget(field);
    change((current) => ({ ...current, [field]: value }));
  };
  const text = (field: Field, autoComplete: string) => ({ name: field, value: draft[field], autoComplete, error: problems[field], onChange: (event: { target: { value: string } }) => set(field)(event.target.value) });

  const save = () =>
    run(
      async () => {
        const kept = await browserApi<Profile>("/users/me/profile", {
          method: "PUT",
          // The version just stored, until the page is read again with it or with a later one.
          headers: versioned(Math.max(profile.version, stored)),
          body: Object.fromEntries(FIELDS.map((field) => [field, draft[field].trim() || null])),
        });
        setStored(kept.version);
        settle(draft);
      },
      { done: t("profile.saved") },
    );

  return (
    <Card>
      <CardContent sx={{ p: { xs: 2.5, md: 4 } }}>
        <Stack
          component="form"
          spacing={3}
          onSubmit={(event) => {
            event.preventDefault();
            if (dirty) void save();
          }}
        >
          <Grid container spacing={2.5}>
            <Grid size={{ xs: 12, md: 6 }}>
              <TextField label={t("profile.username")} value={account.username ?? ""} disabled />
            </Grid>
            <Grid size={{ xs: 12, md: 6 }}>
              <TextField label={t("profile.email")} value={account.email ?? ""} disabled />
            </Grid>
            <Grid size={{ xs: 12, md: 6 }}>
              <TextField label={t("profile.given")} {...text("given_name", "given-name")} />
            </Grid>
            <Grid size={{ xs: 12, md: 6 }}>
              <TextField label={t("profile.family")} {...text("family_name", "family-name")} />
            </Grid>
            <Grid size={12}>
              <TextField label={t("profile.display")} hint={t("profile.display.hint")} {...text("display_name", "nickname")} />
            </Grid>
            <Grid size={{ xs: 12, md: 6 }}>
              <SelectField label={t("profile.language")} value={draft.language_code} error={problems["language_code"]} onChange={set("language_code")} options={[{ value: "", label: t("profile.language.auto") }, ...languages.map((l) => ({ value: l, label: languageName(l) }))]} />
            </Grid>
            <Grid size={{ xs: 12, md: 6 }}>
              <SelectField
                label={t("profile.timezone")}
                searchPlaceholder={t("select.search")}
                noMatch={t("select.nomatch")}
                value={draft.time_zone}
                error={problems["time_zone"]}
                onChange={set("time_zone")}
                options={[{ value: "", label: t("profile.timezone.auto") }, ...zones]}
              />
            </Grid>
          </Grid>
          <ChangesBar open={dirty} label={t("account.tab.profile")} message={t("changes.unsaved")} saveLabel={t("profile.save")} discardLabel={t("changes.discard")} busy={busy} onSave={() => void save()} onDiscard={discard} />
          {guard}
        </Stack>
      </CardContent>
    </Card>
  );
}
