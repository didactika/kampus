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
 * events and the actions the modules offer, with what the action needs; a rule turned on or off, or removed.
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
import { useMemo, useState } from "react";

import { Button, ConfirmDialog, Icon, Loading, RowList, Row, SectionCard, SelectField, StatusBadge, TextField } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { Failure } from "../../shell/Failure";
import { FormDialog } from "../../shell/FormDialog";
import { PageHeader } from "../../shell/PageHeader";
import { useAction } from "../../shell/useAction";
import { useRead } from "../../shell/useRead";
import { complete, type Parameter, type Parameters, RuleParameters } from "./RuleParameters";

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
  readonly actions: readonly { readonly code: string; readonly summary: string; readonly params: readonly Parameter[]; readonly needs: readonly string[] }[];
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
  const { t, or, date } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true });
  const [open, setOpen] = useState(false);
  const [removing, setRemoving] = useState<RuleView | null>(null);
  const [asked, setAsked] = useState<RuleView | null>(null);
  const runs = useRead<readonly RunView[]>(asked && `/customise/rules/${asked.id}/runs`);
  // An action acts on what the event tells, so only the events that tell what some action needs are offered.
  const { triggers, actionsOf } = useMemo(() => {
    const actionsOf = (trigger: string) => {
      const told = vocabulary.triggers.find((one) => one.code === trigger)?.fields ?? [];
      return vocabulary.actions.filter((action) => action.needs.every((field) => told.includes(field)));
    };
    return { triggers: vocabulary.triggers.filter((one) => actionsOf(one.code).length > 0), actionsOf };
  }, [vocabulary]);
  const start = { name: "", trigger: triggers[0]?.code ?? "", action: actionsOf(triggers[0]?.code ?? "")[0]?.code ?? "", params: {} as Parameters };
  const [draft, setDraft] = useState(start);
  const chosen = vocabulary.actions.find((action) => action.code === draft.action);
  const summary = (code: string) => or(`${code}.event`, vocabulary.triggers.find((tr) => tr.code === code)?.summary ?? code);
  const chooseTrigger = (trigger: string) => {
    const possible = actionsOf(trigger);
    const kept = possible.some((action) => action.code === draft.action);
    setDraft({ ...draft, trigger, ...(kept ? {} : { action: possible[0]?.code ?? "", params: {} }) });
  };

  const toggle = (rule: RuleView, enabled: boolean) =>
    run(
      () =>
        browserApi(`/customise/rules/${rule.id}`, {
          method: "PUT",
          headers: versioned(rule.version),
          body: { name: rule.name, trigger: rule.trigger, conditions: rule.conditions ?? null, actions: rule.actions, enabled },
        }),
      { done: enabled ? t("admin.rules.on") : t("admin.rules.off") },
    );

  const add = () =>
    run(
      async () => {
        await browserApi(`/customise/scopes/${scope}/rules`, { method: "POST", body: { name: draft.name.trim(), trigger: draft.trigger, actions: [{ action: draft.action, params: draft.params }], enabled: true } });
        setOpen(false);
        setDraft(start);
      },
      { done: t("admin.rules.added"), otherwise: t("admin.rules.failed") },
    );

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={t("admin.page.rules")}
        lead={t("admin.page.rules.lead")}
        actions={
          <Button variant="filled" icon="add" disabled={!triggers.length} onClick={() => setOpen(true)}>
            {t("admin.rules.add")}
          </Button>
        }
      />
      {!triggers.length ? (
        <Typography color="text.secondary" sx={{ p: 2, border: 1, borderStyle: "dashed", borderColor: "divider", borderRadius: "var(--k-shape-large)" }}>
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
                      <IconButton aria-label={t("admin.rules.runs")} onClick={() => setAsked(rule)}>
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
      <FormDialog open={open} title={t("admin.rules.add")} submit={t("admin.rules.add")} icon="add" busy={busy} ready={Boolean(draft.name.trim() && draft.trigger && chosen && complete(chosen.params, draft.params))} onSubmit={() => void add()} onClose={() => setOpen(false)}>
        <TextField label={t("admin.rules.name")} required autoFocus value={draft.name} error={problems["name"]} onChange={(event) => (forget("name"), setDraft({ ...draft, name: event.target.value }))} />
        <SelectField label={t("admin.rules.trigger")} value={draft.trigger} error={problems["trigger"]} searchPlaceholder={t("select.search")} noMatch={t("select.nomatch")} onChange={chooseTrigger} options={triggers.map((tr) => ({ value: tr.code, label: summary(tr.code) }))} />
        <SelectField label={t("admin.rules.action")} value={draft.action} onChange={(action) => setDraft({ ...draft, action, params: {} })} options={actionsOf(draft.trigger).map((a) => ({ value: a.code, label: or(`${a.code}.action`, a.summary) }))} />
        {chosen ? <RuleParameters key={chosen.code} campus={scope} action={chosen.code} declared={chosen.params} values={draft.params} problem={(key) => problems[`actions[0].params.${key}`]} onChange={(params) => (forget(), setDraft({ ...draft, params }))} /> : null}
      </FormDialog>
      <Dialog open={asked !== null} onClose={() => setAsked(null)} fullWidth maxWidth="sm">
        <DialogTitle>{t("admin.rules.runs.of", { name: asked?.name ?? "" })}</DialogTitle>
        <DialogContent>
          {runs.failure ? (
            <Failure error={runs.failure as Error} onRetry={runs.again} />
          ) : !runs.data ? (
            <Loading label={t("admin.loading")} />
          ) : runs.data.length ? (
            <RowList label={t("admin.rules.runs")}>
              {runs.data.map((r, index) => (
                <Row
                  key={`${r.at}-${index}`}
                  icon={r.error ? "error" : "check_circle"}
                  tone={r.error ? "error" : "success"}
                  title={date(r.at)}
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
          <Button variant="text" onClick={() => setAsked(null)}>
            {t("action.close")}
          </Button>
        </DialogActions>
      </Dialog>
      <ConfirmDialog
        open={removing !== null}
        title={t("admin.rules.remove.title", { name: removing?.name ?? "" })}
        confirmLabel={t("admin.rules.remove")}
        cancelLabel={t("action.cancel")}
        busy={busy}
        onConfirm={() => removing && void run(() => browserApi(`/customise/rules/${removing.id}`, { method: "DELETE" }).then(() => setRemoving(null)), { done: t("admin.rules.removed") })}
        onClose={() => setRemoving(null)}
      >
        {t("admin.rules.remove.lead")}
      </ConfirmDialog>
    </Stack>
  );
}
