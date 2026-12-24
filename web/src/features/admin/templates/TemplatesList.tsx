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
 * The page templates of the campus for a kind of page: in the order they are tried, the ones of the scopes above
 * read only; a template is added empty or from a page as it is now, renamed, moved, deleted and opened.
 */

import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useState } from "react";

import { Button, ConfirmDialog, Icon, moved, OrderButtons, RowList, Row, SectionCard, SelectField, StatusBadge, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { PageHeader } from "../../shell/PageHeader";
import { useAction } from "../../shell/useAction";
import { codeOf } from "../code";
import { labelOf, TEMPLATE_KINDS, type TemplateKind, type TemplateSummary } from "./types";

/** The props of `TemplatesList`. */
export interface TemplatesListProps {
  /** The scope of the campus, which owns the templates managed here. */
  readonly campus: string;
  /** The scope of the person, whose home a template may start from. */
  readonly mine: string;
  readonly kind: TemplateKind;
  readonly templates: readonly TemplateSummary[];
}

/** Where a new template starts from. */
type Start = "empty" | "campus" | "mine";

/** `<TemplatesList campus={campus} mine={scope} kind="customise.dashboard" templates={…} />` */
export function TemplatesList({ campus, mine, kind, templates }: TemplatesListProps) {
  const { t, language } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true, words: { "customise.template_code_taken": t("admin.templates.taken"), "customise.template_in_use": t("admin.templates.inuse") } });
  const [adding, setAdding] = useState(false);
  const [name, setName] = useState("");
  const [start, setStart] = useState<Start>("campus");
  const [renaming, setRenaming] = useState<TemplateSummary | null>(null);
  const [removing, setRemoving] = useState<TemplateSummary | null>(null);
  const own = templates.filter((x) => !x.inherited);

  const move = (index: number, by: number) =>
    run(() => browserApi(`/customise/scopes/${campus}/templates/order`, { method: "PUT", body: { page_kind: kind, templates: moved(own.map((x) => x.id), index, by) } }), { done: t("admin.templates.moved") });

  const add = () =>
    run(
      async () => {
        await browserApi(`/customise/scopes/${campus}/templates`, {
          method: "POST",
          body: { page_kind: kind, code: codeOf(name, "template"), labels: { [language]: name.trim() }, ...(start === "empty" ? {} : { from: start === "mine" ? mine : campus }) },
        });
        setAdding(false);
      },
      { done: t("admin.templates.added") },
    );

  const rename = (template: TemplateSummary) =>
    run(
      async () => {
        await browserApi(`/customise/templates/${template.id}`, { method: "PUT", body: { code: template.code, labels: { ...template.labels, [language]: name.trim() }, version: template.version } });
        setRenaming(null);
      },
      { done: t("admin.templates.renamed") },
    );

  const starts: { readonly value: Start; readonly label: string }[] = [
    { value: "campus", label: t(kind === "customise.dashboard" ? "admin.templates.start.campus" : "admin.templates.start.campus.course") },
    ...(kind === "customise.dashboard" ? [{ value: "mine" as Start, label: t("admin.templates.start.mine") }] : []),
    { value: "empty", label: t("admin.templates.start.empty") },
  ];

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={t("admin.page.templates")}
        lead={t("admin.templates.lead")}
        tabs={
          <Tabs value={kind} aria-label={t("admin.page.templates")}>
            {TEMPLATE_KINDS.map((value) => (
              <Tab key={value} value={value} component={Link} href={`/admin/appearance/templates?kind=${value}`} label={t(`admin.templates.kind.${value}`)} />
            ))}
          </Tabs>
        }
      />
      <SectionCard
        icon="dashboard_customize"
        title={t(`admin.templates.kind.${kind}`)}
        lead={t(`admin.templates.kind.${kind}.lead`)}
        actions={
          <Button
            variant="filled"
            icon="add"
            onClick={() => {
              setName("");
              setStart("campus");
              setAdding(true);
            }}
          >
            {t("admin.templates.add")}
          </Button>
        }
      >
        {templates.length ? (
          <RowList label={t("admin.page.templates")}>
            {templates.map((template) => {
              const index = own.findIndex((x) => x.id === template.id);
              return (
                <Row
                  key={template.id}
                  icon={template.locked ? "lock" : "dashboard_customize"}
                  title={template.inherited ? labelOf(template, language) : <Link href={`/admin/appearance/templates/${template.id}`}>{labelOf(template, language)}</Link>}
                  meta={
                    <Stack direction="row" spacing={1} sx={{ alignItems: "center" }}>
                      {template.inherited ? <StatusBadge tone="neutral" label={t("admin.templates.inherited")} /> : <span>{t("admin.templates.position", { n: index + 1 })}</span>}
                      {template.locked ? <StatusBadge tone="warning" label={t("admin.templates.locked")} /> : null}
                    </Stack>
                  }
                  actions={
                    template.inherited ? null : (
                      <Stack direction="row">
                        <OrderButtons index={index} count={own.length} disabled={busy} onMove={(by) => void move(index, by)} labels={{ up: t("admin.templates.up"), down: t("admin.templates.down") }} names={{ up: t("admin.templates.up.of", { name: labelOf(template, language) }), down: t("admin.templates.down.of", { name: labelOf(template, language) }) }} />
                        <Tooltip title={t("admin.templates.rename")}>
                          <IconButton
                            size="small"
                            aria-label={t("admin.templates.rename.of", { name: labelOf(template, language) })}
                            onClick={() => {
                              setName(labelOf(template, language));
                              setRenaming(template);
                            }}
                          >
                            <Icon name="edit" size="small" />
                          </IconButton>
                        </Tooltip>
                        <Tooltip title={t("admin.templates.delete")}>
                          <IconButton size="small" aria-label={t("admin.templates.delete.of", { name: labelOf(template, language) })} onClick={() => setRemoving(template)}>
                            <Icon name="delete" size="small" />
                          </IconButton>
                        </Tooltip>
                      </Stack>
                    )
                  }
                />
              );
            })}
          </RowList>
        ) : (
          <Typography color="text.secondary">{t("admin.templates.none")}</Typography>
        )}
      </SectionCard>
      <FormDialog open={adding} title={t("admin.templates.add")} submit={t("admin.templates.add.one")} icon="add" busy={busy} maxWidth="xs" ready={Boolean(name.trim())} onSubmit={() => void add()} onClose={() => setAdding(false)}>
        <TextField label={t("admin.templates.name")} required autoFocus value={name} error={problems["labels"] ?? problems["code"]} onChange={(event) => (forget(), setName(event.target.value))} />
        <SelectField label={t("admin.templates.start")} value={start} onChange={(value) => setStart(value as Start)} options={starts} />
      </FormDialog>
      <FormDialog open={renaming !== null} title={t("admin.templates.rename")} submit={t("admin.templates.save")} busy={busy} maxWidth="xs" ready={Boolean(name.trim())} onSubmit={() => renaming && void rename(renaming)} onClose={() => setRenaming(null)}>
        <TextField label={t("admin.templates.name")} required autoFocus value={name} error={problems["labels"]} onChange={(event) => (forget(), setName(event.target.value))} />
      </FormDialog>
      <ConfirmDialog
        open={removing !== null}
        title={t("admin.templates.delete")}
        confirmLabel={t("admin.templates.delete")}
        cancelLabel={t("action.cancel")}
        tone="danger"
        busy={busy}
        onClose={() => setRemoving(null)}
        onConfirm={() => removing && void run(() => browserApi(`/customise/templates/${removing.id}`, { method: "DELETE" }).then(() => setRemoving(null)), { done: t("admin.templates.deleted") })}
      >
        {removing ? t("admin.templates.delete.lead", { name: labelOf(removing, language) }) : null}
      </ConfirmDialog>
    </Stack>
  );
}
