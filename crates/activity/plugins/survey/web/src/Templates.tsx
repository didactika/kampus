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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** Questions kept to be used again: chosen to start from them, deleted, or kept with a name in the course or above it. */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useEffect, useState } from "react";

import type { Schema } from "@kampus/sdk";
import { Button, ConfirmDialog, Loading, Row, RowList, SelectField, TextField } from "@kampus/ui";
import { browserApi, Failure, FormDialog, useAction, useI18n, useRead } from "@kampus/web/host/client";

import type { Question } from "./survey";

/** The templates a survey may use, and where they may be kept. */
type Kept = Schema<"ActivitySurveyTemplates">;

/** The kinds of place, with the name of each. */
const PLACES = ["course", "category", "campus"] as const;

/** The key of the name of a kind of place. */
const placeOf = (kind: string) => `activity_survey.place.${PLACES.find((one) => one === kind) ?? "category"}` as const;

/** The props of `UseTemplate`. */
export interface UseTemplateProps {
  readonly module: string;
  readonly open: boolean;
  /** Takes its questions. */
  readonly onUse: (questions: readonly Question[]) => void;
  readonly onClose: () => void;
}

/** `<UseTemplate module={id} open={open} onUse={add} onClose={close} />` */
export function UseTemplate({ module, open, onUse, onClose }: UseTemplateProps) {
  const { t } = useI18n();
  const path = `/activity_survey/surveys/${module}/templates`;
  const { data, failure, again } = useRead<Kept>(open ? path : null);
  const [gone, setGone] = useState<Kept["items"][number] | null>(null);
  const { busy, run } = useAction();
  const use = (id: string) => run(async () => onUse((await browserApi<{ readonly questions: Question[] }>(`${path}/${id}`)).questions));
  const remove = async () => {
    if (gone) await run(() => browserApi(`${path}/${gone.id}`, { method: "DELETE" }), { done: t("activity_survey.template.deleted") });
    setGone(null);
    again();
  };
  const place = (scope: string) => t(placeOf(data?.places.find((one) => one.scope === scope)?.kind ?? ""));
  return (
    <Dialog open={open} onClose={onClose} fullWidth maxWidth="sm">
      <DialogTitle>{t("activity_survey.template.use")}</DialogTitle>
      <DialogContent>
        <Stack spacing={2}>
          <Typography variant="body2" color="text.secondary">
            {t("activity_survey.template.lead")}
          </Typography>
          {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
          {!data && !failure ? <Loading label={t("activity_survey.reading")} /> : null}
          {data && data.items.length === 0 ? <Typography>{t("activity_survey.template.none")}</Typography> : null}
          {data?.items.length ? (
            <RowList label={t("activity_survey.template.use")}>
              {data.items.map((one) => (
                <Row
                  key={one.id}
                  title={one.name}
                  meta={t("activity_survey.template.about", { place: place(one.scope), questions: t("activity_survey.questions.n", { n: one.questions }) })}
                  actions={
                    <Stack direction="row" spacing={1}>
                      {one.may_delete ? (
                        <Button variant="text" tone="danger" size="small" disabled={busy} aria-label={t("activity_survey.template.delete.of", { name: one.name })} onClick={() => setGone(one)}>
                          {t("activity_survey.delete")}
                        </Button>
                      ) : null}
                      <Button variant="tonal" size="small" disabled={busy} aria-label={t("activity_survey.template.add.of", { name: one.name })} onClick={() => void use(one.id)}>
                        {t("activity_survey.template.add")}
                      </Button>
                    </Stack>
                  }
                />
              ))}
            </RowList>
          ) : null}
        </Stack>
      </DialogContent>
      <DialogActions>
        <Button variant="text" onClick={onClose}>
          {t("activity_survey.close")}
        </Button>
      </DialogActions>
      <ConfirmDialog open={gone !== null} tone="danger" title={t("activity_survey.template.delete.title", { name: gone?.name ?? "" })} confirmLabel={t("activity_survey.delete")} cancelLabel={t("activity_survey.cancel")} busy={busy} onConfirm={() => void remove()} onClose={() => setGone(null)}>
        {t("activity_survey.template.delete.lead")}
      </ConfirmDialog>
    </Dialog>
  );
}

/** The props of `KeepTemplate`. */
export interface KeepTemplateProps {
  readonly module: string;
  /** The name it is offered with. */
  readonly title: string;
  readonly open: boolean;
  readonly onClose: () => void;
}

/** `<KeepTemplate module={id} title={title} open={open} onClose={close} />` */
export function KeepTemplate({ module, title, open, onClose }: KeepTemplateProps) {
  const { t } = useI18n();
  const path = `/activity_survey/surveys/${module}/templates`;
  const { data } = useRead<Kept>(open ? path : null);
  const places = data?.places.filter((one) => one.may_keep) ?? [];
  const [name, setName] = useState(title);
  const [scope, setScope] = useState("");
  useEffect(() => setName(title), [title, open]);
  const chosen = scope || places[0]?.scope || "";
  const { busy, run, problems, forget } = useAction({ words: { "activity_survey.template_exists": t("activity_survey.failed.template"), "activity_survey.templates_full": t("activity_survey.failed.full") } });
  const keep = async () => {
    if (await run(() => browserApi(path, { method: "POST", body: { name, scope: chosen } }), { done: t("activity_survey.template.kept") })) onClose();
  };
  return (
    <FormDialog open={open} title={t("activity_survey.template.keep")} lead={t("activity_survey.template.keep.lead")} submit={t("activity_survey.save")} busy={busy} ready={name.trim() !== "" && chosen !== ""} onSubmit={() => void keep()} onClose={onClose} maxWidth="xs">
      <TextField label={t("activity_survey.template.name")} value={name} required {...(problems["name"] ? { error: problems["name"] } : {})} onChange={(event) => (forget("name"), setName(event.target.value))} inputProps={{ maxLength: 200 }} />
      <SelectField label={t("activity_survey.template.place")} value={chosen} onChange={setScope} options={places.map((one) => ({ value: one.scope, label: t(placeOf(one.kind)) }))} />
      {data && places.length === 0 ? <Typography color="text.secondary">{t("activity_survey.template.nowhere")}</Typography> : null}
    </FormDialog>
  );
}
