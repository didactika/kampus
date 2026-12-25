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

/**
 * The questions of a survey as they are prepared: written, moved, copied and taken away one by one, and saved all
 * together. One of them is open at a time. They start from others kept before or from a file, and are kept or taken the
 * same way.
 */

import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";
import Card from "@mui/material/Card";
import ListItemIcon from "@mui/material/ListItemIcon";
import Menu from "@mui/material/Menu";
import MenuItem from "@mui/material/MenuItem";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { type ChangeEvent, useEffect, useRef, useState } from "react";

import { Button, ChangesBar, Icon, IconTile, moved, OrderButtons, StatusBadge, useToast, VisuallyHidden } from "@kampus/ui";
import { ApiError, browserApi, EmptyState, ItemMenu, useAction, useI18n, useLeaveGuard, versioned } from "@kampus/web/host/client";

import { before, beginning, fileOf, KINDS, newQuestion, questionsOf, renewed, settled, wrongOf } from "./exchange";
import { QuestionFields } from "./QuestionFields";
import { asks, type Kind, type Question, type Survey } from "./survey";
import { KeepTemplate, UseTemplate } from "./Templates";

/** The most questions of a survey. */
const MOST = 200;

/** The props of `Questions`. */
export interface QuestionsProps {
  readonly module: string;
  /** The scope of the activity, where the files of its notes go. */
  readonly scope: string;
  /** What the activity is called: the name of the file. */
  readonly title: string;
  readonly survey: Survey;
}

/** `<Questions module={id} scope={scope} title={title} survey={survey} />` */
export function Questions({ module, scope, title, survey }: QuestionsProps) {
  const { t } = useI18n();
  const toast = useToast();
  const path = `/activity_survey/surveys/${module}`;
  const [questions, setQuestions] = useState<readonly Question[]>(survey.questions);
  const [open, setOpen] = useState<string | null>(null);
  const [wrong, setWrong] = useState<Readonly<Record<string, string>>>({});
  const [templates, setTemplates] = useState<"use" | "keep" | null>(null);
  const upload = useRef<HTMLInputElement>(null);
  const list = useRef<HTMLOListElement>(null);
  const added = useRef<string | null>(null);
  const [adding, setAdding] = useState<HTMLElement | null>(null);
  useEffect(() => setQuestions(survey.questions), [survey]);
  const dirty = questions !== survey.questions;
  const guard = useLeaveGuard(dirty);
  const { busy, run } = useAction({
    refresh: true,
    stale: t("activity_survey.failed.stale"),
    words: { "activity_survey.question_answered": t("activity_survey.failed.used"), "activity_survey.responses_waiting": t("activity_survey.failed.waiting"), "activity_survey.questions_invalid": t("activity_survey.failed.questions") },
  });
  // What was just added is where the person goes on writing.
  useEffect(() => {
    if (!added.current) return;
    document.getElementById(`edit-${added.current}`)?.querySelector<HTMLElement>("input, textarea")?.focus();
    added.current = null;
  }, [questions]);

  const change = (next: readonly Question[]) => {
    const kept = settled(next);
    if (kept.some((question, index) => question.depends !== next[index]?.depends)) toast(t("activity_survey.depends.lost"), "warning");
    setQuestions(kept);
  };
  const write = (id: string, part: Partial<Question>) => {
    change(questions.map((question) => (question.id === id ? { ...question, ...part } : question)));
    setWrong(({ [id]: _, ...others }) => others);
  };
  const put = (some: readonly Question[], after = questions.findIndex((one) => one.id === open)) => {
    const at = after < 0 ? questions.length : after + 1;
    change([...questions.slice(0, at), ...some, ...questions.slice(at)]);
    const first = some[0];
    if (some.length !== 1 || !first) return;
    added.current = first.id;
    setOpen(first.id);
  };
  const add = (kind: Kind) => {
    setAdding(null);
    put([newQuestion(kind)]);
  };
  const append = (some: readonly Question[]) => {
    change([...questions, ...some].slice(0, MOST));
    setOpen(null);
  };
  const save = async () => {
    const problems = Object.fromEntries(
      questions.flatMap((question) => {
        const problem = wrongOf(question);
        return problem ? [[question.id, t(`activity_survey.fix.${problem}`)]] : [];
      }),
    );
    setWrong(problems);
    const first = questions.find((question) => problems[question.id]);
    if (first) {
      setOpen(first.id);
      added.current = null;
      setTimeout(() => document.getElementById(`edit-${first.id}`)?.scrollIntoView({ block: "center" }));
      return;
    }
    await run(
      async () => {
        try {
          await browserApi(`${path}/questions`, { method: "PUT", headers: versioned(survey.version), body: { questions } });
        } catch (failure) {
          if (failure instanceof ApiError) setWrong(Object.fromEntries(failure.fields.map(({ field }) => [field.split(".")[0], t("activity_survey.fix.other")])));
          throw failure;
        }
        setOpen(null);
      },
      { done: t("activity_survey.saved") },
    );
  };
  const download = () =>
    run(
      async () => {
        const set = await browserApi<{ readonly questions: Question[] }>(`${path}/questions`);
        const link = document.createElement("a");
        link.href = URL.createObjectURL(new Blob([fileOf(set.questions)], { type: "application/json" }));
        link.download = `${title}.json`;
        link.click();
        URL.revokeObjectURL(link.href);
      },
      { refresh: false },
    );
  const bring = async (event: ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    event.target.value = "";
    const found = file ? questionsOf(await file.text()) : null;
    if (found) append(found);
    else if (file) toast(t("activity_survey.failed.file"), "danger");
  };
  const full = questions.length >= MOST;
  const kindOf = ({ kind }: Question) => t(kind === "section" ? "activity_survey.section" : `activity_survey.kind.${kind}`);
  const named = (question: Question) => question.text?.trim() || beginning(question.content) || kindOf(question);

  return (
    <Stack spacing={2}>
      {survey.answered ? <Alert severity="info">{t("activity_survey.used")}</Alert> : null}
      <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1, alignItems: "center" }}>
        <Typography variant="body2" color="text.secondary" sx={{ flex: 1, minInlineSize: "12rem" }}>
          {t("activity_survey.questions.n", { n: questions.filter(asks).length })}
        </Typography>
        <Button variant="filled" icon="add" aria-haspopup="menu" aria-expanded={adding !== null} disabled={full || busy} onClick={(event) => setAdding(event.currentTarget)}>
          {t("activity_survey.add")}
        </Button>
        <ItemMenu
          label={t("activity_survey.more")}
          disabled={busy}
          actions={[
            !full && { label: t("activity_survey.template.use"), icon: "library_add", onSelect: () => setTemplates("use") },
            !dirty && questions.length > 0 && { label: t("activity_survey.template.keep"), icon: "bookmark", onSelect: () => setTemplates("keep") },
            !full && { label: t("activity_survey.file.in"), icon: "upload", onSelect: () => upload.current?.click() },
            !dirty && questions.length > 0 && { label: t("activity_survey.file.out"), icon: "download", onSelect: () => void download() },
          ]}
        />
        <input ref={upload} type="file" accept="application/json,.json" hidden onChange={(event) => void bring(event)} />
      </Stack>
      <Menu anchorEl={adding} open={adding !== null} onClose={() => setAdding(null)} slotProps={{ list: { "aria-label": t("activity_survey.add") } }}>
        {KINDS.map(({ kind, icon }) => (
          <MenuItem key={kind} onClick={() => add(kind)}>
            <ListItemIcon sx={{ color: "inherit" }}>
              <Icon name={icon} size="small" />
            </ListItemIcon>
            {t(`activity_survey.kind.${kind}`)}
          </MenuItem>
        ))}
      </Menu>
      {questions.length === 0 ? <EmptyState icon="list_alt" message={t("activity_survey.questions.none")} /> : null}
      <Box ref={list} component="ol" sx={{ listStyle: "none", m: 0, p: 0, display: "grid", gap: 1.5 }}>
        {questions.map((question, index) => {
          const editing = open === question.id;
          const name = named(question);
          return (
            <Card key={question.id} component="li" id={`edit-${question.id}`} sx={{ scrollMarginBlock: 96, ...(wrong[question.id] ? { borderColor: "error.main" } : {}) }}>
              <Stack direction="row" spacing={1.5} sx={{ alignItems: "center", px: { xs: 1.5, sm: 2 }, py: 1.5 }}>
                <IconTile name={KINDS.find(({ kind }) => kind === question.kind)?.icon ?? "notes"} size="small" />
                <Box sx={{ flex: 1, minInlineSize: 0 }}>
                  <Typography component="h2" variant="body1" sx={{ fontWeight: 600, overflowWrap: "anywhere" }}>
                    {name}
                    {question.required ? <VisuallyHidden> {t("activity_survey.required")}</VisuallyHidden> : null}
                  </Typography>
                  <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", columnGap: 1, rowGap: 0.5, alignItems: "center" }}>
                    <Typography variant="body2" color="text.secondary">
                      {kindOf(question)}
                    </Typography>
                    {question.required ? <StatusBadge tone="neutral" label={t("activity_survey.required.badge")} /> : null}
                    {question.depends ? <StatusBadge tone="info" label={t("activity_survey.depends.badge")} /> : null}
                  </Stack>
                </Box>
                <Box sx={{ display: { xs: "none", sm: "block" } }}>
                  <OrderButtons
                    index={index}
                    count={questions.length}
                    disabled={busy}
                    onMove={(by) => change(moved(questions, index, by))}
                    labels={{ up: t("activity_survey.up"), down: t("activity_survey.down") }}
                    names={{ up: t("activity_survey.up.of", { name }), down: t("activity_survey.down.of", { name }) }}
                  />
                </Box>
                <Button variant={editing ? "tonal" : "text"} size="small" icon={editing ? "check" : "edit"} aria-expanded={editing} aria-label={t(editing ? "activity_survey.done.of" : "activity_survey.edit.of", { name })} onClick={() => setOpen(editing ? null : question.id)}>
                  {t(editing ? "activity_survey.done" : "activity_survey.edit")}
                </Button>
                <ItemMenu
                  label={t("activity_survey.actions.of", { name })}
                  disabled={busy}
                  actions={[
                    index > 0 && { label: t("activity_survey.up"), icon: "arrow_upward", onSelect: () => change(moved(questions, index, -1)) },
                    index < questions.length - 1 && { label: t("activity_survey.down"), icon: "arrow_downward", onSelect: () => change(moved(questions, index, 1)) },
                    !full && { label: t("activity_survey.copy"), icon: "content_copy", onSelect: () => put(renewed([question]).map((copy) => ({ ...copy, depends: question.depends ?? null })), index) },
                    { label: t("activity_survey.delete"), icon: "delete", danger: true, onSelect: () => change(questions.filter((one) => one.id !== question.id)) },
                  ]}
                />
              </Stack>
              {wrong[question.id] ? (
                <Typography variant="body2" color="error" role="alert" sx={{ px: 2, pb: 1.5 }}>
                  {wrong[question.id]}
                </Typography>
              ) : null}
              {editing ? (
                <Box sx={{ px: { xs: 1.5, sm: 2 }, pb: 2 }}>
                  <QuestionFields question={question} before={before(questions, index)} scope={scope} disabled={busy} onWrite={(part) => write(question.id, part)} />
                </Box>
              ) : null}
            </Card>
          );
        })}
      </Box>
      <ChangesBar open={dirty} message={t("activity_survey.unsaved")} label={t("activity_survey.unsaved")} saveLabel={t("activity_survey.save")} discardLabel={t("activity_survey.discard")} busy={busy} onSave={() => void save()} onDiscard={() => (setQuestions(survey.questions), setWrong({}))} />
      <UseTemplate module={module} open={templates === "use"} onUse={(some) => (append(renewed(some)), setTemplates(null))} onClose={() => setTemplates(null)} />
      <KeepTemplate module={module} title={title} open={templates === "keep"} onClose={() => setTemplates(null)} />
      {guard}
    </Stack>
  );
}
