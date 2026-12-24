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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * The options of a choice: the person marks what they choose and sends it, and changes it or takes it back while it may
 * be. Each option says the places it has left and, when the results are shown, how many people chose it and, if names
 * are too, who they are.
 */

import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";
import Checkbox from "@mui/material/Checkbox";
import Radio from "@mui/material/Radio";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useEffect, useId, useState } from "react";

import { Button, StatusBadge, Tally } from "@kampus/ui";
import { browserApi, EmptyState, useAction, useI18n } from "@kampus/web/host/client";

import { type Choice, type Option, share } from "./choice";
import { WhoChose } from "./WhoChose";

/** The props of `Options`. */
export interface OptionsProps {
  readonly module: string;
  /** What the activity is called: the name of the group of its options. */
  readonly title: string;
  readonly choice: Choice;
}

/** `<Options module={id} title={title} choice={choice} />` */
export function Options({ module, title, choice }: OptionsProps) {
  const { t, date, number } = useI18n();
  const name = useId();
  const { busy, run } = useAction({
    refresh: true,
    words: {
      "activity_choice.option_full": t("activity_choice.failed.full"),
      "activity_choice.closed": t("activity_choice.closed"),
      "activity_choice.not_open": t("activity_choice.early"),
      "activity_choice.answered": t("activity_choice.failed.answered"),
      "activity_choice.options_changed": t("activity_choice.failed.changed"),
      "activity_choice.option_unknown": t("activity_choice.failed.changed"),
    },
  });
  const { options, mine, results, window } = choice;
  const [marked, setMarked] = useState<readonly string[]>(mine);
  const [shown, setShown] = useState<Option | null>(null);
  const kept = mine.join();
  useEffect(() => setMarked(kept ? kept.split(",") : []), [kept]);

  const send = (chosen: readonly string[], done: string) => run(() => browserApi(`/activity_choice/choices/${module}/answer`, { method: "PUT", body: { options: chosen } }), { done });
  const mark = (id: string) => setMarked((now) => (!choice.several ? [id] : now.includes(id) ? now.filter((one) => one !== id) : [...now, id]));
  const same = marked.length === mine.length && marked.every((id) => mine.includes(id));
  const people = results.people ?? 0;

  if (options.length === 0) return <EmptyState icon="how_to_vote" message={t("activity_choice.empty")} />;
  const Mark = choice.several ? Checkbox : Radio;
  return (
    <Stack component="form" method="post" spacing={2} onSubmit={(event) => (event.preventDefault(), void send(marked, t("activity_choice.sent")))}>
      {window === "early" ? <Alert severity="info">{t("activity_choice.early")}</Alert> : null}
      {window === "closed" ? <Alert severity="info">{t("activity_choice.closed")}</Alert> : null}
      <Box component="fieldset" sx={{ border: 0, m: 0, p: 0, minInlineSize: 0, display: "grid", gap: 1 }}>
        <Typography component="legend" variant="subtitle2" sx={{ p: 0, mb: 1 }}>
          {t(choice.several ? "activity_choice.options.several" : "activity_choice.options.one", { title })}
        </Typography>
        {options.map((option) => {
          const own = mine.includes(option.id);
          const on = marked.includes(option.id);
          const words = `${name}-${option.id}`;
          return (
            <Box
              key={option.id}
              sx={{ border: 1, borderColor: on ? "primary.main" : "divider", bgcolor: on ? "action.selected" : undefined, borderRadius: "var(--k-shape-large)", px: 1.5, py: 1, display: "grid", gridTemplateColumns: "auto minmax(0, 1fr)", columnGap: 1, alignItems: "start" }}
            >
              <Mark
                name={name}
                value={option.id}
                checked={on}
                disabled={!choice.may_answer || busy || (option.full && !own)}
                onChange={() => mark(option.id)}
                slotProps={{ input: { id: `${words}-mark`, "aria-labelledby": words } }}
              />
              <Stack spacing={0.75} sx={{ minInlineSize: 0, py: 1 }}>
                <Stack component="label" htmlFor={`${words}-mark`} direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1, alignItems: "center" }}>
                  <Typography component="span" id={words} sx={{ overflowWrap: "anywhere", fontWeight: own ? 600 : 400 }}>
                    {option.text}
                  </Typography>
                  {own ? <StatusBadge tone="success" label={t("activity_choice.mine")} /> : null}
                  {option.full ? <StatusBadge tone="neutral" label={t("activity_choice.full")} /> : null}
                </Stack>
                {typeof option.left === "number" && !option.full ? (
                  <Typography variant="body2" color="text.secondary">
                    {t("activity_choice.left", { n: option.left, total: option.places ?? option.left })}
                  </Typography>
                ) : null}
                {typeof option.answers === "number" ? (
                  <Stack direction="row" spacing={1} sx={{ alignItems: "center" }}>
                    <Tally value={option.answers} total={people} label={t("activity_choice.tally", { name: option.text })} text={t("activity_choice.share", { n: number(option.answers), share: number(Math.round(share(option.answers, people) * 100)) })} />
                    {results.named ? (
                      <Button variant="text" size="small" icon="group" disabled={option.answers === 0} aria-label={t("activity_choice.who.of", { name: option.text })} onClick={() => setShown(option)}>
                        {t("activity_choice.who")}
                      </Button>
                    ) : null}
                  </Stack>
                ) : null}
              </Stack>
            </Box>
          );
        })}
      </Box>
      {choice.may_answer || choice.may_withdraw ? (
        <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1 }}>
          <Button type="submit" variant="filled" icon="check" busy={busy} disabled={!choice.may_answer || marked.length === 0 || same}>
            {t(mine.length ? "activity_choice.change" : "activity_choice.send")}
          </Button>
          {mine.length ? (
            <Button variant="text" icon="undo" disabled={busy || !choice.may_withdraw} onClick={() => void send([], t("activity_choice.withdrawn"))}>
              {t("activity_choice.withdraw")}
            </Button>
          ) : null}
        </Stack>
      ) : null}
      <Stack spacing={0.5}>
        {results.tell_names && choice.may_answer ? (
          <Typography variant="body2" color="text.secondary">
            {t("activity_choice.names")}
          </Typography>
        ) : null}
        {choice.answered_at ? (
          <Typography variant="body2" color="text.secondary" suppressHydrationWarning>
            {t(choice.by_other ? "activity_choice.when.other" : "activity_choice.when", { when: date(choice.answered_at) })}
          </Typography>
        ) : null}
        <Typography variant="body2" color="text.secondary">
          {results.shown === "shown" ? t("activity_choice.people", { n: people }) : t(`activity_choice.results.${results.shown}`)}
        </Typography>
      </Stack>
      <WhoChose module={module} option={shown} onClose={() => setShown(null)} />
    </Stack>
  );
}
