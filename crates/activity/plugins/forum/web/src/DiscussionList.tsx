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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * The discussions of a forum a page at a time, those that go first and then by their last message, each with what is new in it.
 * The search finds messages, and a new discussion is written here, over the list.
 */

import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useState } from "react";

import { Button, Icon, ListToolbar, Loading, SelectField, StatusBadge } from "@kampus/ui";
import { browserApi, EmptyState, Failure, type Served, useAction, useAddress, useGo, useI18n, usePagedRead, useRead, useViewing } from "@kampus/web/host/client";

import { type Discussion, discussionHref, type Discussions, discussionsAddress, type Forum, type Found, type Place, refusals, searches, USUAL } from "./forum";
import { Composer, NoticesDialog } from "./lazy";
import type { Written } from "./Composer";
import { useUnsent } from "./useUnsent";

/** The props of `DiscussionList`. */
export interface DiscussionListProps {
  readonly place: Place;
  readonly forum: Forum;
  /** The first page the address asks for. */
  readonly served: Served<Discussions>;
}

/** `<DiscussionList place={place} forum={forum} served={{ address, page }} />` */
export function DiscussionList({ place, forum, served }: DiscussionListProps) {
  const { t } = useI18n();
  const viewing = useViewing();
  const go = useGo();
  const [asked, ask] = useAddress(USUAL);
  const { page, reading, failure, again, pager } = usePagedRead(discussionsAddress(place.module, asked), served);
  const action = useAction({ words: refusals(t) });
  const { busy, run, refreshing } = useAction({ refresh: true });
  const [starting, setStarting] = useState(false);
  const [choosing, setChoosing] = useState(false);
  const { onDirty, leave, asking } = useUnsent();
  const found = searches(asked.q);
  const filtered = asked.show !== USUAL.show || asked.group !== USUAL.group;

  const start = (written: Written, key: string) =>
    action.run(
      async () => {
        const body = { title: written.title, body: written.body, files: written.files.map((file) => file.id), groups: written.groups, key };
        const made = await browserApi<readonly string[]>(`/activity_forum/forums/${place.module}/discussions`, { method: "POST", body });
        if (made.length === 1 && made[0]) go(discussionHref(place.href, made[0]));
        else setStarting(false);
      },
      { done: t(`activity_forum.started.${forum.kind}`), refresh: written.groups.length > 1 },
    );
  const begin = (
    <Button variant="filled" icon="add" onClick={() => setStarting(true)}>
      {t(`activity_forum.start.${forum.kind}`)}
    </Button>
  );

  return (
    <Stack spacing={2}>
      {starting ? (
        <Box sx={{ p: 2, border: 1, borderColor: "divider", borderRadius: "var(--k-shape-large)" }}>
          <Composer
            label={t(`activity_forum.start.${forum.kind}`)}
            scope={place.scope}
            takes={forum}
            titled
            groups={{ of: forum.groups, everybody: forum.for_everybody }}
            hint={forum.edit_minutes > 0 ? t("activity_forum.edit.hint", { n: forum.edit_minutes }) : undefined}
            submit={t("activity_forum.publish")}
            action={action}
            onSend={start}
            onCancel={() =>
              leave(() => {
                action.forget();
                setStarting(false);
              })
            }
            onDirty={onDirty}
          />
        </Box>
      ) : null}
      <ListToolbar
        search={asked.q}
        onSearch={(q) => ask({ q })}
        searchLabel={t("activity_forum.search")}
        filtersLabel={t("activity_forum.filters")}
        resetLabel={t("activity_forum.filters.reset")}
        activeFilters={Number(asked.show !== USUAL.show) + Number(asked.group !== USUAL.group)}
        onReset={() => ask({ show: USUAL.show, group: USUAL.group })}
        filters={
          <>
            <SelectField label={t("activity_forum.show")} value={asked.show} onChange={(show) => ask({ show })} options={(["all", "unread"] as const).map((value) => ({ value, label: t(`activity_forum.show.${value}`) }))} />
            {forum.groups.length ? (
              <SelectField label={t("activity_forum.group")} value={asked.group} onChange={(group) => ask({ group })} options={[{ value: "", label: t("activity_forum.group.all") }, ...forum.groups.map((group) => ({ value: group.id, label: group.name ?? "" }))]} />
            ) : null}
          </>
        }
        actions={
          <>
            <Button variant="outlined" icon="notifications" disabled={viewing} onClick={() => setChoosing(true)}>
              {t("activity_forum.notices")}
            </Button>
            <Button
              variant="outlined"
              icon="done_all"
              busy={busy || refreshing}
              disabled={viewing || forum.unread === 0}
              onClick={() => void run(() => browserApi(`/activity_forum/forums/${place.module}/reading`, { method: "POST" }), { done: t("activity_forum.read.all.done") }).then((done) => done && again())}
            >
              {t("activity_forum.read.all")}
            </Button>
            {forum.may_start && !starting ? begin : null}
          </>
        }
      />
      {choosing ? <NoticesDialog module={place.module} kind={forum.kind} following={forum.following} onClose={() => setChoosing(false)} /> : null}
      {forum.why_not && forum.why_not !== "activity_forum.not_yours_to_start" ? (
        <Typography variant="body2" color="text.secondary">
          {t(`activity_forum.why.${forum.why_not.replace("activity_forum.", "")}`)}
        </Typography>
      ) : null}
      {found ? (
        <Results place={place} words={asked.q} />
      ) : (
        <>
          {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
          {page.items.length ? (
            <Box component="ul" aria-label={t(`activity_forum.list.${forum.kind}`)} aria-busy={reading} sx={{ listStyle: "none", m: 0, p: 0 }}>
              {page.items.map((one) => (
                <DiscussionRow key={one.id} place={place} discussion={one} />
              ))}
            </Box>
          ) : (
            <EmptyState icon="forum" message={t(filtered ? "activity_forum.none.found" : `activity_forum.none.${forum.kind}`)} action={!filtered && forum.may_start && !starting ? begin : undefined} />
          )}
          {pager}
        </>
      )}
      {asking}
    </Stack>
  );
}

/** A discussion of the list: its title, who started it, who wrote last and how much of it is new. */
function DiscussionRow({ place, discussion }: { readonly place: Place; readonly discussion: Discussion }) {
  const { t, relative } = useI18n();
  const { unread, last, answers } = discussion;
  const title = discussion.title ?? t("activity_forum.untitled");
  const told = [
    t("activity_forum.row.by", { name: discussion.author?.name ?? t("activity_forum.nobody"), when: relative(discussion.created_at) }),
    last && answers ? t("activity_forum.row.last", { name: last.author?.name ?? t("activity_forum.nobody"), when: relative(last.at) }) : null,
  ];
  return (
    <Box
      component="li"
      sx={{
        position: "relative",
        display: "flex",
        flexDirection: { xs: "column", sm: "row" },
        alignItems: { sm: "center" },
        gap: { xs: 0.75, sm: 2 },
        px: 1.5,
        py: 1.5,
        borderTop: 1,
        borderColor: "divider",
        "&:first-of-type": { borderTop: 0 },
        "&:hover": { bgcolor: "action.hover" },
        "&:focus-within": { outline: "2px solid var(--k-palette-primary-main)", outlineOffset: -2 },
      }}
    >
      <Box sx={{ flex: 1, minInlineSize: 0 }}>
        <Stack direction="row" sx={{ alignItems: "center", flexWrap: "wrap", columnGap: 1, rowGap: 0.5 }}>
          <Stack direction="row" spacing={1} sx={{ alignItems: "center", minInlineSize: 0 }}>
            {discussion.pinned ? <Icon name="keep" size="small" label={t("activity_forum.pinned")} sx={{ color: "primary.main" }} /> : null}
            <Typography
              component={Link}
              href={discussionHref(place.href, discussion.id)}
              sx={{ color: "text.primary", textDecoration: "none", overflowWrap: "anywhere", minInlineSize: 0, fontWeight: unread ? 700 : 500, "&:focus-visible": { outline: 0 }, "&::after": { content: '""', position: "absolute", inset: 0 } }}
            >
              {title}
            </Typography>
          </Stack>
          {discussion.group ? <StatusBadge label={discussion.group.name ?? t("activity_forum.group.gone")} /> : null}
          {discussion.closed ? <StatusBadge label={t("activity_forum.closed")} /> : null}
        </Stack>
        <Typography variant="caption" color="text.secondary" component="p" suppressHydrationWarning>
          {told.filter(Boolean).join(" · ")}
        </Typography>
      </Box>
      <Stack direction="row" spacing={1} sx={{ flex: "none", alignItems: "center" }}>
        {unread ? <StatusBadge tone="primary" label={unread > 99 ? t("activity_forum.unread.most") : t("activity_forum.unread", { n: unread })} /> : null}
        <Typography variant="body2" color="text.secondary">
          {answers == null ? t("activity_forum.answer.first.short") : t("activity_forum.answers", { n: answers })}
        </Typography>
      </Stack>
    </Box>
  );
}

/** The messages with some words. */
function Results({ place, words }: { readonly place: Place; readonly words: string }) {
  const { t, date } = useI18n();
  const { data, reading, failure, again } = useRead<readonly Found[]>(`/activity_forum/forums/${place.module}/search?${new URLSearchParams({ search: words })}`);
  if (failure) return <Failure error={failure as Error} onRetry={again} />;
  if (!data) return <Loading label={t("activity_forum.searching")} />;
  if (data.length === 0) return <EmptyState icon="search" message={t("activity_forum.none.found")} />;
  return (
    <Stack spacing={1} aria-busy={reading}>
      <Typography variant="body2" color="text.secondary" role="status">
        {data.length === 50 ? t("activity_forum.found.many") : t("activity_forum.found", { n: data.length })}
      </Typography>
      <Box component="ul" aria-label={t("activity_forum.found.list")} sx={{ listStyle: "none", m: 0, p: 0 }}>
        {data.map((one) => (
          <Box component="li" key={one.message} sx={{ position: "relative", px: 1.5, py: 1.5, borderTop: 1, borderColor: "divider", "&:first-of-type": { borderTop: 0 }, "&:hover": { bgcolor: "action.hover" } }}>
            <Typography component={Link} href={discussionHref(place.href, one.discussion, one.message)} sx={{ color: "text.primary", textDecoration: "none", fontWeight: 600, overflowWrap: "anywhere", "&::after": { content: '""', position: "absolute", inset: 0 } }}>
              {one.title ?? t("activity_forum.untitled")}
            </Typography>
            <Typography variant="body2" sx={{ overflowWrap: "anywhere" }}>
              {one.around}
            </Typography>
            <Typography variant="caption" color="text.secondary" suppressHydrationWarning>
              {t("activity_forum.row.by", { name: one.author?.name ?? t("activity_forum.nobody"), when: date(one.created_at) })}
            </Typography>
          </Box>
        ))}
      </Box>
    </Stack>
  );
}
