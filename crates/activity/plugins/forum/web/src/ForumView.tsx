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

/**
 * What a forum shows inside the page the campus gives it: what it is about and its discussions or, when the address says one
 * or the forum is a single one, that discussion where the person left it.
 */

import Stack from "@mui/material/Stack";

import { SectionCard } from "@kampus/ui";
import { activityHref, type ActivityPageProps, ApiError, Content, EmptyState, requestI18n, serverApi } from "@kampus/web/host";
import { askedOf, TABLE_SIZE } from "@kampus/web/host/lists";

import { type Discussions, discussionsAddress, type Forum, type Messages, partAddress, USUAL } from "./forum";
import { Conversation, DiscussionList } from "./lazy";

/** A parameter of the address with a single value. */
const one = (value: string | readonly string[] | undefined): string | undefined => (typeof value === "string" && value ? value : undefined);

/** A discussion where the person left it, or where they were sent; nothing when it is no longer there. */
async function opened(discussion: string, message?: string): Promise<Messages | null> {
  try {
    return await serverApi<Messages>(partAddress(discussion, message ? { message } : { unread: "true" }));
  } catch (failure) {
    if (failure instanceof ApiError && [404, 422].includes(failure.status)) return null;
    throw failure;
  }
}

/** Reads the forum as the person finds it. */
export async function ForumView({ course, module, settings, asked }: ActivityPageProps) {
  const [forum, { t }] = await Promise.all([serverApi<Forum>(`/activity_forum/forums/${module.id}`), requestI18n()]);
  const text = settings["about"];
  const about = typeof text === "string" && text.trim() ? <Content html={text} sx={{ maxInlineSize: "75ch", overflowWrap: "anywhere" }} /> : null;
  const place = { href: activityHref(course.id, module.id), module: module.id, scope: module.scope };
  const single = forum.kind === "single";
  const discussion = one(asked["discussion"]) ?? (single ? forum.main[0]?.discussion : undefined);

  if (discussion) {
    const messages = await opened(discussion, one(asked["message"]));
    return (
      <Stack spacing={3}>
        {single && about ? <SectionCard title={t("activity_forum.about.title")}>{about}</SectionCard> : null}
        {messages ? (
          <Conversation key={discussion} place={place} forum={forum} read={messages} sent={one(asked["message"]) ?? null} />
        ) : (
          <EmptyState icon="forum" message={t("activity_forum.gone")} />
        )}
      </Stack>
    );
  }
  if (single) return <EmptyState icon="forum" message={t("activity_forum.no_group")} />;
  const usual = askedOf(USUAL, asked);
  const address = discussionsAddress(module.id, usual)(TABLE_SIZE);
  const page = await serverApi<Discussions>(address);
  return (
    <SectionCard title={t(`activity_forum.list.${forum.kind}`)} lead={forum.kind === "questions" ? t("activity_forum.list.questions.lead") : undefined}>
      <Stack spacing={3}>
        {about}
        <DiscussionList place={place} forum={forum} served={{ address, page }} />
      </Stack>
    </SectionCard>
  );
}
