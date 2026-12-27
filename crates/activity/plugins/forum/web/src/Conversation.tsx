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
 * A discussion: the message that starts it and its answers, each followed by those that hang from it, from where the person
 * left it. What comes before and after is brought as it is asked for, what is shown is noted as read, and people answer,
 * change and delete where they read.
 */

import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";
import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useEffect, useRef, useState } from "react";

import { Button, ConfirmDialog, Icon, PillSelect, StatusBadge, useToast } from "@kampus/ui";
import { browserApi, EmptyState, ItemMenu, useAction, useGo, useI18n, useViewing, versioned } from "@kampus/web/host/client";

import type { Written } from "./Composer";
import { type Discussion, discussionHref, type Forum, type Message, type Messages, partAddress, type Place, refusals, withAnswer, withChanged, withEarlier, withLater } from "./forum";
import { Composer, VersionsDialog } from "./lazy";
import { MessageItem } from "./MessageItem";
import { useShown } from "./useShown";
import { useUnsent } from "./useUnsent";

/** The props of `Conversation`. */
export interface ConversationProps {
  readonly place: Place;
  readonly forum: Forum;
  /** The part of the discussion the person comes to. */
  readonly read: Messages;
  /** The message they were sent to. */
  readonly sent: string | null;
}

/** What is being written: an answer to a message, or to the discussion without one; or a change of a message. */
type Writing = { readonly what: "answer"; readonly to: Message | null } | { readonly what: "edit"; readonly message: Message } | null;

/** `<Conversation place={place} forum={forum} read={messages} sent={id} />` */
export function Conversation({ place, forum, read, sent }: ConversationProps) {
  const { t, number } = useI18n();
  const viewing = useViewing();
  const toast = useToast();
  const go = useGo();
  const [now, setNow] = useState(read);
  const [writing, setWriting] = useState<Writing>(null);
  const { onDirty, leave, asking } = useUnsent();
  const [gone, setGone] = useState<Message | null>(null);
  const [versions, setVersions] = useState<string | null>(null);
  const [target, setTarget] = useState(sent);
  const words = refusals(t);
  const sending = useAction({ words, stale: t("activity_forum.failed.changed") });
  const reading = useAction({ words });
  const { discussion, first, items } = now;
  const end = useShown(now, !viewing && read.discussion.unread > 0);
  const single = forum.kind === "single";
  const path = `/activity_forum/discussions/${discussion.id}`;

  /** The first message that was new when the person came, which has a line over it. */
  const [fresh] = useState(() => (read.previous || first?.unread === false ? read.items.find((one) => one.unread)?.id : undefined) ?? null);

  // The person is taken to the message they were sent to, or to the first new one, once.
  const arrived = useRef<string | null>(null);
  useEffect(() => {
    const id = target ?? (arrived.current === null ? fresh : null);
    if (!id || arrived.current === id) return;
    arrived.current = id;
    const node = document.getElementById(`message-${id}`);
    node?.scrollIntoView({ block: "start" });
    if (target) node?.focus({ preventScroll: true });
  }, [target, fresh, now]);

  const bring = (turn: Parameters<typeof partAddress>[1], put: (now: Messages, part: Messages) => Messages) =>
    void reading.run(async () => {
      const part = await browserApi<Messages>(partAddress(discussion.id, turn));
      setNow((shown) => put(shown, part));
    });
  /** Goes on to write something else, or nothing. */
  const write = (next: Writing) =>
    leave(() => {
      sending.forget();
      setWriting(next);
    });
  const close = () => write(null);

  const answer = (to: Message | null) => (written: Written, key: string) =>
    sending.run(async () => {
      const body = { parent: to?.id ?? null, body: written.body, files: written.files.map((file) => file.id), private: written.private, key };
      const made = await browserApi<Message>(`${path}/messages`, { method: "POST", body });
      // The answers that waited for this one are read from now on.
      const next = discussion.answer_first ? null : withAnswer(now, made);
      setNow(next ?? (await browserApi<Messages>(partAddress(discussion.id, { message: made.id }))));
      setTarget(made.id);
      setWriting(null);
    });
  const change = (message: Message) => (written: Written) =>
    sending.run(async () => {
      const body = { title: written.title || null, body: written.body, files: written.files.map((file) => file.id) };
      const made = await browserApi<Message>(`/activity_forum/messages/${message.id}`, { method: "PUT", body, headers: versioned(message.version) });
      setNow((shown) => withChanged(shown, made, message.id === first?.id ? written.title.trim() : undefined));
      setWriting(null);
    });
  const remove = async () => {
    if (!gone) return;
    const whole = gone.id === first?.id;
    const done = await sending.run(
      async () => {
        await browserApi(`/activity_forum/messages/${gone.id}`, { method: "DELETE" });
        if (whole) go(place.href);
        else setNow(await browserApi<Messages>(partAddress(discussion.id, now.items[0] && now.items[0].id !== gone.id && now.previous ? { message: now.items[0].id } : {})));
      },
      { done: t(whole ? "activity_forum.deleted.whole" : "activity_forum.deleted.done") },
    );
    if (done) setGone(null);
  };
  const arrange = (how: { readonly pinned?: boolean; readonly closed?: boolean }) =>
    void reading.run(async () => {
      const told = await browserApi<Discussion>(path, { method: "PATCH", body: how });
      setNow((shown) => ({ ...shown, discussion: told }));
    });
  const follow = () => {
    const follows = !discussion.follows;
    void reading.run(
      async () => {
        await browserApi(`${path}/following`, { method: "PUT", body: { follows } });
        setNow((shown) => ({ ...shown, discussion: { ...shown.discussion, follows } }));
      },
      { done: t(follows ? "activity_forum.follow.on" : "activity_forum.follow.off") },
    );
  };
  const copy = async (message: Message) => {
    await navigator.clipboard.writeText(new URL(discussionHref(place.href, discussion.id, message.id), window.location.href).href);
    toast(t("activity_forum.link.copied"), "success");
  };

  const composer = (to: Message | null) => (
    <Composer
      label={to ? t("activity_forum.answer.to", { name: to.author?.name ?? t("activity_forum.nobody") }) : t("activity_forum.answer.own")}
      scope={place.scope}
      takes={forum}
      alone={forum.rights.answer_privately && (to ?? first)?.mine === false ? ((to ?? first)?.author?.name ?? null) : null}
      hint={forum.edit_minutes > 0 ? t("activity_forum.edit.hint", { n: forum.edit_minutes }) : undefined}
      submit={t("activity_forum.send")}
      action={sending}
      onSend={answer(to)}
      onCancel={close}
      onDirty={onDirty}
    />
  );
  const item = (message: Message) => {
    const starts = message.id === first?.id;
    if (writing?.what === "edit" && writing.message.id === message.id) {
      return (
        <Composer
          key={message.id}
          label={t("activity_forum.edit")}
          scope={place.scope}
          takes={forum}
          titled={starts}
          start={{ title: starts ? (discussion.title ?? "") : "", body: message.body, files: message.files }}
          submit={t("activity_forum.save")}
          icon="save"
          action={sending}
          onSend={change(message)}
          onCancel={close}
          onDirty={onDirty}
        />
      );
    }
    const answering = writing?.what === "answer" && writing.to?.id === message.id;
    return (
      <MessageItem
        key={message.id}
        message={message}
        title={starts ? <Heading discussion={discussion} /> : undefined}
        under={!starts && message.under != null}
        sent={message.id === target}
        end={end}
        versioned={forum.rights.manage}
        onAnswer={!starts && discussion.may_answer && !message.private && !message.deleted && !answering ? () => write({ what: "answer", to: message }) : undefined}
        onEdit={() => write({ what: "edit", message })}
        onDelete={() => setGone(message)}
        onVersions={() => setVersions(message.id)}
        onLink={() => void copy(message)}
      >
        {answering ? composer(message) : null}
      </MessageItem>
    );
  };
  const total = discussion.answers ?? 0;
  const { pinned, closed } = discussion;

  return (
    <Card>
      <CardContent sx={{ p: { xs: 1.5, md: 3 }, "&:last-child": { pb: { xs: 1.5, md: 3 } } }}>
        <Stack spacing={2}>
          <Stack direction="row" sx={{ alignItems: "center", flexWrap: "wrap", gap: 1 }}>
            {single ? null : (
              <Button variant="text" icon="arrow_back" href={place.href}>
                {t("activity_forum.back")}
              </Button>
            )}
            {forum.main.length > 1 ? (
              <PillSelect label={t("activity_forum.group")} icon="groups" value={discussion.id} onChange={(id) => go(discussionHref(place.href, id))} options={forum.main.map((one) => ({ value: one.discussion, label: one.group?.name ?? t("activity_forum.group.all") }))} />
            ) : null}
            <Box sx={{ flex: 1 }} />
            <Button variant={discussion.follows ? "tonal" : "outlined"} icon={discussion.follows ? "notifications_active" : "notifications"} title={t("activity_forum.follow.lead")} disabled={viewing || reading.busy} onClick={follow}>
              {t(discussion.follows ? "activity_forum.following" : "activity_forum.follow")}
            </Button>
            {!viewing && (forum.rights.pin || forum.rights.close) ? (
              <ItemMenu
                label={t("activity_forum.discussion.actions")}
                disabled={reading.busy}
                actions={[
                  forum.rights.pin && !single && { label: t(pinned ? "activity_forum.unpin" : "activity_forum.pin"), icon: pinned ? "keep_off" : "keep", onSelect: () => arrange({ pinned: !pinned }) },
                  forum.rights.close && closed !== "idle" && { label: t(closed ? "activity_forum.open" : "activity_forum.close"), icon: closed ? "lock_open" : "lock", onSelect: () => arrange({ closed: !closed }) },
                ]}
              />
            ) : null}
          </Stack>
          {first ? item(first) : null}
          {closed ? <Alert severity="info">{t(closed === "idle" ? "activity_forum.closed.idle" : "activity_forum.closed.told")}</Alert> : null}
          {discussion.answer_first ? <Alert severity="info">{t("activity_forum.answer.first")}</Alert> : null}
          {total ? (
            <Typography variant="subtitle2" component="h3">
              {now.previous || now.next ? t("activity_forum.range", { from: number(now.before + 1), to: number(now.before + items.filter((one) => !one.deleted).length), total: number(total) }) : t("activity_forum.answers", { n: total })}
            </Typography>
          ) : null}
          {now.previous ? (
            <Button variant="outlined" icon="keyboard_arrow_up" busy={reading.busy} onClick={() => bring({ before: now.previous ?? "" }, withEarlier)} sx={{ alignSelf: "center" }}>
              {t("activity_forum.earlier")}
            </Button>
          ) : null}
          {items.length ? (
            <Stack component="ol" aria-label={t("activity_forum.answers.list")} spacing={1} sx={{ listStyle: "none", m: 0, p: 0 }}>
              {items.map((message) => (
                <li key={message.id}>
                  {message.id === fresh ? (
                    <Typography variant="caption" component="p" sx={{ display: "flex", alignItems: "center", gap: 1, my: 1, fontWeight: 700, color: "primary.main", "&::before, &::after": { content: '""', flex: 1, borderTop: 1, borderColor: "primary.main" } }}>
                      {t("activity_forum.from.here")}
                    </Typography>
                  ) : null}
                  {item(message)}
                </li>
              ))}
            </Stack>
          ) : !discussion.answer_first && !first ? (
            <EmptyState icon="forum" message={t("activity_forum.none.single")} />
          ) : null}
          {now.next ? (
            <Button variant="outlined" icon="keyboard_arrow_down" busy={reading.busy} onClick={() => bring({ after: now.next ?? "" }, withLater)} sx={{ alignSelf: "center" }}>
              {t("activity_forum.more")}
            </Button>
          ) : null}
          {discussion.may_answer ? (
            writing?.what === "answer" && !writing.to ? (
              composer(null)
            ) : (
              <Button variant="filled" icon="send" onClick={() => write({ what: "answer", to: null })} disabled={viewing} sx={{ alignSelf: "flex-start" }}>
                {t(single ? "activity_forum.write" : "activity_forum.answer.own")}
              </Button>
            )
          ) : discussion.why_not && !closed && discussion.why_not !== "activity_forum.not_yours_to_answer" ? (
            <Typography variant="body2" color="text.secondary">
              {t(`activity_forum.why.${discussion.why_not.replace("activity_forum.", "")}`)}
            </Typography>
          ) : null}
        </Stack>
      </CardContent>
      <ConfirmDialog
        open={gone !== null}
        tone="danger"
        title={t(gone?.id === first?.id ? "activity_forum.delete.title.whole" : "activity_forum.delete.title")}
        confirmLabel={t("activity_forum.delete")}
        cancelLabel={t("activity_forum.cancel")}
        busy={sending.busy}
        onConfirm={() => void remove()}
        onClose={() => setGone(null)}
      >
        {t(gone?.id === first?.id ? "activity_forum.delete.lead.whole" : "activity_forum.delete.lead")}
      </ConfirmDialog>
      {asking}
      {versions ? <VersionsDialog message={versions} onClose={() => setVersions(null)} /> : null}
    </Card>
  );
}

/** The title of a discussion, with how it stands. */
function Heading({ discussion }: { readonly discussion: Discussion }) {
  const { t } = useI18n();
  return (
    <Stack direction="row" sx={{ alignItems: "center", flexWrap: "wrap", columnGap: 1, rowGap: 0.5, mb: 0.5 }}>
      {discussion.pinned ? <Icon name="keep" size="small" label={t("activity_forum.pinned")} sx={{ color: "primary.main" }} /> : null}
      <Typography variant="h3" component="h2" sx={{ overflowWrap: "anywhere", minInlineSize: 0 }}>
        {discussion.title ?? t("activity_forum.untitled")}
      </Typography>
      {discussion.group ? <StatusBadge label={discussion.group.name ?? t("activity_forum.group.gone")} /> : null}
      {discussion.closed ? <StatusBadge label={t("activity_forum.closed")} /> : null}
    </Stack>
  );
}
