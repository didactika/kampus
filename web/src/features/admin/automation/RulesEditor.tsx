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
 * The rules of the campus: what triggers each, whether it runs, and its last runs; a rule written in a dialog from the
 * events and the actions the modules offer; a rule turned on or off, or removed.
 */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ConfirmDialog, Icon, Loading, RowList, Row, SectionCard, SelectField, StatusBadge, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { formatDate } from "../../../i18n/translator";
import { PageHeader } from "../../shell/PageHeader";

/** A rule as the server answers it. */
export interface RuleView {
  readonly id: string;
  readonly name: string;
  readonly trigger: string;
  readonly conditions: unknown;
  readonly actions: readonly { readonly action: string; readonly params?: Record<string, unknown> }[];
  readonly enabled: boolean;
  readonly version: number;
}

/** What rules are written with. */
export interface Vocabulary {
  readonly triggers: readonly { readonly code: string; readonly summary: string; readonly fields: readonly string[] }[];
  readonly actions: readonly { readonly code: string; readonly summary: string; readonly params: readonly { readonly key: string; readonly required: boolean }[] }[];
}

/** A run of a rule. */
interface RunView {
  readonly at: string;
  readonly outcome: string;
  readonly actions_done: number;
  readonly error: string | null;
}

/** `<RulesEditor scope={campus} rules={rules} vocabulary={vocabulary} />` */
export function RulesEditor({ scope, rules, vocabulary }: { readonly scope: string; readonly rules: readonly RuleView[]; readonly vocabulary: Vocabulary }) {
  const { t, language } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [open, setOpen] = useState(false);
  const [removing, setRemoving] = useState<RuleView | null>(null);
  const [runs, setRuns] = useState<{ readonly rule: RuleView; readonly list: readonly RunView[] | null } | null>(null);
  const [busy, setBusy] = useState(false);
  const [draft, setDraft] = useState({ name: "", trigger: vocabulary.triggers[0]?.code ?? "", action: vocabulary.actions[0]?.code ?? "" });
  const summary = (code: string) => vocabulary.triggers.find((tr) => tr.code === code)?.summary ?? code;

  async function run(work: () => Promise<unknown>, done: string) {
    setBusy(true);
    try {
      await work();
      toast(t(done), "success");
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  const toggle = (rule: RuleView, enabled: boolean) =>
    run(
      () =>
        browserApi(`/customise/rules/${rule.id}`, {
          method: "PUT",
          headers: { "If-Match": `"${rule.version}"` },
          body: { name: rule.name, trigger: rule.trigger, conditions: rule.conditions ?? null, actions: rule.actions, enabled },
        }),
      enabled ? "admin.rules.on" : "admin.rules.off",
    );

  async function showRuns(rule: RuleView) {
    setRuns({ rule, list: null });
    setRuns({ rule, list: await browserApi<RunView[]>(`/customise/rules/${rule.id}/runs`).catch(() => []) });
  }

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={t("admin.page.rules")}
        lead={t("admin.page.rules.lead")}
        actions={
          <Button variant="filled" icon="add" disabled={!vocabulary.actions.length} onClick={() => setOpen(true)}>
            {t("admin.rules.add")}
          </Button>
        }
      />
      {!vocabulary.actions.length ? (
        <Typography color="text.secondary" sx={{ p: 2, border: 1, borderStyle: "dashed", borderColor: "divider", borderRadius: 3 }}>
          {t("admin.rules.no.actions")}
        </Typography>
      ) : null}
      <SectionCard title={t("admin.rules.list")}>
        {rules.length ? (
          <RowList label={t("admin.rules.list")}>
            {rules.map((rule) => (
              <Row
                key={rule.id}
                icon="bolt"
                title={rule.name}
                meta={t("admin.rules.when", { event: summary(rule.trigger), n: rule.actions.length })}
                actions={
                  <Stack direction="row" spacing={0.5} sx={{ alignItems: "center" }}>
                    <Switch checked={rule.enabled} disabled={busy} onChange={(event) => void toggle(rule, event.target.checked)} slotProps={{ input: { "aria-label": t("admin.rules.enabled.of", { name: rule.name }) } }} />
                    <Tooltip title={t("admin.rules.runs")}>
                      <IconButton aria-label={t("admin.rules.runs")} onClick={() => void showRuns(rule)}>
                        <Icon name="history" size="small" />
                      </IconButton>
                    </Tooltip>
                    <Tooltip title={t("admin.rules.remove")}>
                      <IconButton aria-label={t("admin.rules.remove")} onClick={() => setRemoving(rule)}>
                        <Icon name="delete" size="small" />
                      </IconButton>
                    </Tooltip>
                  </Stack>
                }
              />
            ))}
          </RowList>
        ) : (
          <Typography color="text.secondary">{t("admin.rules.none")}</Typography>
        )}
      </SectionCard>
      <Dialog open={open} onClose={() => setOpen(false)} fullWidth maxWidth="sm">
        <DialogTitle>{t("admin.rules.add")}</DialogTitle>
        <DialogContent>
          <Stack spacing={2} sx={{ pt: 1 }}>
            <TextField label={t("admin.rules.name")} required autoFocus value={draft.name} onChange={(event) => setDraft({ ...draft, name: event.target.value })} />
            <SelectField label={t("admin.rules.trigger")} value={draft.trigger} onChange={(trigger) => setDraft({ ...draft, trigger })} options={vocabulary.triggers.map((tr) => ({ value: tr.code, label: tr.summary }))} />
            <SelectField label={t("admin.rules.action")} value={draft.action} onChange={(action) => setDraft({ ...draft, action })} options={vocabulary.actions.map((a) => ({ value: a.code, label: a.summary }))} />
          </Stack>
        </DialogContent>
        <DialogActions>
          <Button variant="text" onClick={() => setOpen(false)}>
            {t("changes.discard")}
          </Button>
          <Button
            variant="filled"
            icon="add"
            busy={busy}
            disabled={!draft.name.trim() || !draft.trigger || !draft.action}
            onClick={() =>
              void run(
                () => browserApi(`/customise/scopes/${scope}/rules`, { method: "POST", body: { name: draft.name.trim(), trigger: draft.trigger, actions: [{ action: draft.action, params: {} }], enabled: true } }).then(() => setOpen(false)),
                "admin.rules.added",
              )
            }
          >
            {t("admin.rules.add")}
          </Button>
        </DialogActions>
      </Dialog>
      <Dialog open={runs !== null} onClose={() => setRuns(null)} fullWidth maxWidth="sm">
        <DialogTitle>{t("admin.rules.runs.of", { name: runs?.rule.name ?? "" })}</DialogTitle>
        <DialogContent>
          {!runs?.list ? (
            <Loading label={t("admin.loading")} />
          ) : runs.list.length ? (
            <RowList label={t("admin.rules.runs")}>
              {runs.list.map((r, index) => (
                <Row
                  key={`${r.at}-${index}`}
                  icon={r.error ? "error" : "check_circle"}
                  tone={r.error ? "error" : "success"}
                  title={formatDate(language, r.at)}
                  meta={r.error ?? t("admin.rules.done", { n: r.actions_done })}
                  actions={<StatusBadge label={r.outcome} tone={r.error ? "danger" : "success"} />}
                />
              ))}
            </RowList>
          ) : (
            <Typography color="text.secondary">{t("admin.rules.runs.none")}</Typography>
          )}
        </DialogContent>
        <DialogActions>
          <Button variant="text" onClick={() => setRuns(null)}>
            {t("admin.close")}
          </Button>
        </DialogActions>
      </Dialog>
      <ConfirmDialog
        open={removing !== null}
        title={t("admin.rules.remove.title", { name: removing?.name ?? "" })}
        confirmLabel={t("admin.rules.remove")}
        cancelLabel={t("changes.discard")}
        busy={busy}
        onConfirm={() => removing && void run(() => browserApi(`/customise/rules/${removing.id}`, { method: "DELETE" }).then(() => setRemoving(null)), "admin.rules.removed")}
        onClose={() => setRemoving(null)}
      >
        {t("admin.rules.remove.lead")}
      </ConfirmDialog>
    </Stack>
  );
}
