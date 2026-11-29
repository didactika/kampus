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

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ConfirmDialog, Icon, RowList, Row, SectionCard, SelectField, StatusBadge, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import { useI18n } from "../../../i18n/I18nProvider";
import { PageHeader } from "../../shell/PageHeader";
import { codeOf, labelOf, TEMPLATE_KINDS, type TemplateKind, type TemplateSummary } from "./types";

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
  const router = useRouter();
  const toast = useToast();
  const [adding, setAdding] = useState(false);
  const [name, setName] = useState("");
  const [start, setStart] = useState<Start>("campus");
  const [renaming, setRenaming] = useState<TemplateSummary | null>(null);
  const [removing, setRemoving] = useState<TemplateSummary | null>(null);
  const [busy, setBusy] = useState(false);
  const own = templates.filter((x) => !x.inherited);

  async function act(run: () => Promise<unknown>, done: string): Promise<boolean> {
    setBusy(true);
    try {
      await run();
      toast(done, "success");
      router.refresh();
      return true;
    } catch (error) {
      toast(error instanceof ApiError && error.code === "customise.template_code_taken" ? t("admin.templates.taken") : error instanceof ApiError && error.code === "customise.template_in_use" ? t("admin.templates.inuse") : t("error.generic"), "danger");
      return false;
    } finally {
      setBusy(false);
    }
  }

  function move(index: number, by: number) {
    const ids = own.map((x) => x.id);
    const [taken] = ids.splice(index, 1);
    if (!taken) return;
    ids.splice(index + by, 0, taken);
    void act(() => browserApi(`/customise/scopes/${campus}/templates/order`, { method: "PUT", body: { page_kind: kind, templates: ids } }), t("admin.templates.moved"));
  }

  const starts: { readonly value: Start; readonly label: string }[] = [
    { value: "campus", label: t(kind === "customise.dashboard" ? "admin.templates.start.campus" : "admin.templates.start.campus.course") },
    ...(kind === "customise.dashboard" ? [{ value: "mine" as Start, label: t("admin.templates.start.mine") }] : []),
    { value: "empty", label: t("admin.templates.start.empty") },
  ];

  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("admin.page.templates")} lead={t("admin.templates.lead")} />
      <Tabs value={kind} aria-label={t("admin.page.templates")}>
        {TEMPLATE_KINDS.map((value) => (
          <Tab key={value} value={value} component={Link} href={`/admin/appearance/templates?kind=${value}`} label={t(`admin.templates.kind.${value}`)} />
        ))}
      </Tabs>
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
                        <Tooltip title={t("admin.templates.up")}>
                          <span>
                            <IconButton size="small" aria-label={t("admin.templates.up.of", { name: labelOf(template, language) })} disabled={busy || index === 0} onClick={() => move(index, -1)}>
                              <Icon name="arrow_upward" size="small" />
                            </IconButton>
                          </span>
                        </Tooltip>
                        <Tooltip title={t("admin.templates.down")}>
                          <span>
                            <IconButton size="small" aria-label={t("admin.templates.down.of", { name: labelOf(template, language) })} disabled={busy || index === own.length - 1} onClick={() => move(index, 1)}>
                              <Icon name="arrow_downward" size="small" />
                            </IconButton>
                          </span>
                        </Tooltip>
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
      <Dialog open={adding} onClose={() => !busy && setAdding(false)} fullWidth maxWidth="xs">
        <DialogTitle>{t("admin.templates.add")}</DialogTitle>
        <DialogContent>
          <Stack spacing={2} sx={{ pt: 1 }}>
            <TextField label={t("admin.templates.name")} required value={name} onChange={(event) => setName(event.target.value)} />
            <SelectField label={t("admin.templates.start")} value={start} onChange={(value) => setStart(value as Start)} options={starts} />
          </Stack>
        </DialogContent>
        <DialogActions>
          <Button variant="text" disabled={busy} onClick={() => setAdding(false)}>
            {t("changes.discard")}
          </Button>
          <Button
            variant="filled"
            icon="add"
            busy={busy}
            disabled={!name.trim()}
            onClick={() =>
              void act(
                () =>
                  browserApi(`/customise/scopes/${campus}/templates`, {
                    method: "POST",
                    body: { page_kind: kind, code: codeOf(name), labels: { [language]: name.trim() }, ...(start === "empty" ? {} : { from: start === "mine" ? mine : campus }) },
                  }),
                t("admin.templates.added"),
              ).then((ok) => ok && setAdding(false))
            }
          >
            {t("admin.templates.add.one")}
          </Button>
        </DialogActions>
      </Dialog>
      <Dialog open={renaming !== null} onClose={() => !busy && setRenaming(null)} fullWidth maxWidth="xs">
        <DialogTitle>{t("admin.templates.rename")}</DialogTitle>
        <DialogContent>
          <Stack spacing={2} sx={{ pt: 1 }}>
            <TextField label={t("admin.templates.name")} required value={name} onChange={(event) => setName(event.target.value)} />
          </Stack>
        </DialogContent>
        <DialogActions>
          <Button variant="text" disabled={busy} onClick={() => setRenaming(null)}>
            {t("changes.discard")}
          </Button>
          <Button
            variant="filled"
            icon="check"
            busy={busy}
            disabled={!name.trim()}
            onClick={() =>
              renaming &&
              void act(() => browserApi(`/customise/templates/${renaming.id}`, { method: "PUT", body: { code: renaming.code, labels: { ...renaming.labels, [language]: name.trim() }, version: renaming.version } }), t("admin.templates.renamed")).then((ok) => ok && setRenaming(null))
            }
          >
            {t("admin.templates.save")}
          </Button>
        </DialogActions>
      </Dialog>
      <ConfirmDialog
        open={removing !== null}
        title={t("admin.templates.delete")}
        confirmLabel={t("admin.templates.delete")}
        cancelLabel={t("changes.discard")}
        tone="danger"
        busy={busy}
        onClose={() => setRemoving(null)}
        onConfirm={() => removing && void act(() => browserApi(`/customise/templates/${removing.id}`, { method: "DELETE" }), t("admin.templates.deleted")).then((ok) => ok && setRemoving(null))}
      >
        {removing ? t("admin.templates.delete.lead", { name: labelOf(removing, language) }) : null}
      </ConfirmDialog>
    </Stack>
  );
}
