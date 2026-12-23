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
 * The words of the notifications of the campus: for a type, a channel and a language, the subject and the text the
 * campus writes instead of those the module ships, saved or taken back to those of the module.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, ConfirmDialog, SectionCard, SelectField, StatusBadge, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import { useI18n } from "../../../i18n/I18nProvider";
import { describe } from "../../notifications/describe";
import { MailPreview } from "./MailPreview";
import type { NotificationTemplate, TypeChannel } from "./types";

/** The channels a template is written for. */
const CHANNELS = ["email", "push"] as const;

/** The props of `Templates`. */
export interface TemplatesProps {
  readonly campus: string;
  /** Every type with the channels it may leave by. */
  readonly types: readonly TypeChannel[];
  /** The templates the campus wrote. */
  readonly templates: readonly NotificationTemplate[];
}

/** `<Templates campus={campus} types={types} templates={templates} />` */
export function Templates({ campus, types, templates }: TemplatesProps) {
  const { t, language, languages } = useI18n();
  const toast = useToast();
  const codes = [...new Set(types.map((type) => type.type))];
  const [written, setWritten] = useState(templates);
  const [type, setType] = useState(codes[0] ?? "");
  const [channel, setChannel] = useState<string>("email");
  const [locale, setLocale] = useState(language);
  const [draft, setDraft] = useState<{ readonly key: string; readonly subject: string; readonly body: string } | null>(null);
  const [resetting, setResetting] = useState(false);
  const [previewing, setPreviewing] = useState<NotificationTemplate | null>(null);
  const [busy, setBusy] = useState(false);

  const key = `${type}/${channel}/${locale}`;
  const kept = written.find((one) => one.type === type && one.channel === channel && one.locale === locale) ?? null;
  const shown = draft?.key === key ? draft : { key, subject: kept?.subject ?? "", body: kept?.body ?? "" };
  const changed = shown.subject !== (kept?.subject ?? "") || shown.body !== (kept?.body ?? "");
  const label = (code: string) => (t(`channel.${code}`) === `channel.${code}` ? code : t(`channel.${code}`));
  const name = (code: string) => {
    try {
      return new Intl.DisplayNames([language], { type: "language" }).of(code) ?? code;
    } catch {
      return code;
    }
  };

  async function save() {
    setBusy(true);
    try {
      const saved = await browserApi<NotificationTemplate>(`/notify/campuses/${campus}/templates`, { method: "PUT", body: { type, channel, locale, subject: shown.subject.trim(), body: shown.body.trim() } });
      setWritten((list) => [...list.filter((one) => !(one.type === type && one.channel === channel && one.locale === locale)), saved]);
      setDraft(null);
      toast(t("admin.notifications.templates.saved"), "success");
    } catch (error) {
      toast(error instanceof ApiError && error.code === "notify.template_invalid" ? t("admin.notifications.templates.invalid") : t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  async function reset() {
    setBusy(true);
    try {
      await browserApi(`/notify/campuses/${campus}/templates/${type}/${channel}/${locale}`, { method: "DELETE" });
      setWritten((list) => list.filter((one) => !(one.type === type && one.channel === channel && one.locale === locale)));
      setDraft(null);
      toast(t("admin.notifications.templates.reset.done"), "success");
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
      setResetting(false);
    }
  }

  if (codes.length === 0) return null;
  return (
    <SectionCard icon="mail" title={t("admin.notifications.templates")} lead={t("admin.notifications.templates.lead")}>
      <Stack spacing={2}>
        <Stack direction={{ xs: "column", md: "row" }} spacing={2}>
          <SelectField label={t("prefs.type")} width="long" value={type} onChange={setType} options={codes.map((code) => ({ value: code, label: describe(t, code) }))} />
          <SelectField label={t("admin.notifications.templates.channel")} width="short" value={channel} onChange={setChannel} options={CHANNELS.map((code) => ({ value: code, label: label(code) }))} />
          <SelectField label={t("admin.notifications.templates.language")} width="short" value={locale} onChange={setLocale} options={languages.map((code) => ({ value: code, label: name(code) }))} />
        </Stack>
        <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
          <StatusBadge label={kept ? t("admin.notifications.templates.own") : t("admin.notifications.templates.shipped")} tone={kept ? "primary" : "neutral"} />
          <Typography variant="body2" color="text.secondary">
            {kept ? t("admin.notifications.templates.own.about") : t("admin.notifications.templates.shipped.about")}
          </Typography>
        </Stack>
        <TextField label={channel === "push" ? t("admin.notifications.templates.heading") : t("admin.notifications.templates.subject")} hint={t("admin.notifications.templates.placeholders", { example: "{{summary}}" })} value={shown.subject} inputProps={{ maxLength: 200 }} onChange={(event) => setDraft({ ...shown, subject: event.target.value })} />
        <TextField label={t("admin.notifications.templates.body")} multiline minRows={5} value={shown.body} onChange={(event) => setDraft({ ...shown, body: event.target.value })} />
        <Stack direction="row" spacing={1} sx={{ flexWrap: "wrap", rowGap: 1 }}>
          <Button variant="filled" icon="save" busy={busy} disabled={!changed || !shown.subject.trim() || !shown.body.trim()} onClick={() => void save()}>
            {t("admin.notifications.templates.save")}
          </Button>
          {channel === "email" ? (
            <Button variant="outlined" icon="visibility" onClick={() => setPreviewing({ type, channel, locale, subject: shown.subject, body: shown.body })}>
              {t("admin.notifications.templates.preview.open")}
            </Button>
          ) : null}
          {changed ? (
            <Button variant="text" disabled={busy} onClick={() => setDraft(null)}>
              {t("changes.discard")}
            </Button>
          ) : null}
          {kept ? (
            <Button variant="text" tone="danger" icon="undo" disabled={busy} onClick={() => setResetting(true)}>
              {t("admin.notifications.templates.reset")}
            </Button>
          ) : null}
        </Stack>
      </Stack>
      {previewing ? <MailPreview campus={campus} template={previewing} onClose={() => setPreviewing(null)} /> : null}
      <ConfirmDialog open={resetting} title={t("admin.notifications.templates.reset")} confirmLabel={t("admin.notifications.templates.reset")} cancelLabel={t("changes.discard")} tone="danger" busy={busy} onClose={() => setResetting(false)} onConfirm={() => void reset()}>
        {t("admin.notifications.templates.reset.lead")}
      </ConfirmDialog>
    </SectionCard>
  );
}
