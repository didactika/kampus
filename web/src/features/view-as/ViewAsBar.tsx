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
 * The bar that says, over every page, that something is seen as another role: which role, where and until when, with
 * the way to leave. It ends by itself when its time runs out and when the person goes to a page of something else, and
 * the page is read again as themselves.
 */

import Box from "@mui/material/Box";
import Typography from "@mui/material/Typography";
import { usePathname, useRouter } from "next/navigation";
import { useEffect, useRef } from "react";

import { Button, Icon } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { isAbsent } from "../../api/problem";
import type { CourseWithOwners, PathScope } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { roleName } from "../admin/roles/words";
import { useAction } from "../shell/useAction";
import { standingOf, type Viewed } from "./place";
import { listenToTabs, stayedAt, tellTabs } from "./tabs";

/** Whether a course is in a scope; one the role does not see is not told, and is taken as in it. */
async function holds(scope: string, course: string): Promise<boolean> {
  try {
    const { scope: own } = await browserApi<CourseWithOwners>(`/courses/courses/${course}`);
    return (await browserApi<readonly PathScope[]>(`/access/scopes/${own}/path`)).some(({ id }) => id === scope);
  } catch {
    return true;
  }
}

/** `<ViewAsBar viewed={null} />`: nothing shows while nothing is seen as another role. */
export function ViewAsBar({ viewed }: { readonly viewed: Viewed | null }) {
  const { t, time } = useI18n();
  const router = useRouter();
  const path = usePathname();
  const { busy, run } = useAction({ refresh: true });
  const place = viewed?.place?.name ?? t(viewed?.view.kind === "campus" ? "viewas.place.campus" : "viewas.place.part");

  const leave = (done: string) =>
    run(
      async () => {
        await browserApi(`/access/scopes/${viewed!.view.scope}/view-as`, { method: "DELETE" }).catch((failure: unknown) => {
          // It ended already: in another tab, or because its time ran out.
          if (!isAbsent(failure)) throw failure;
        });
        tellTabs();
      },
      { done },
    );
  const leaving = useRef(leave);
  leaving.current = leave;

  useEffect(() => listenToTabs(() => router.refresh()), [router]);

  const view = viewed?.view.id;
  useEffect(() => {
    if (!viewed) return undefined;
    const left = new Date(viewed.view.expires_at).getTime() - Date.now();
    const timer = setTimeout(() => void leaving.current(t("viewas.over")), Math.max(0, left));
    return () => clearTimeout(timer);
  }, [view]);

  useEffect(() => {
    if (!viewed || stayedAt(path)) return undefined;
    const standing = standingOf(viewed, path);
    if (standing === "inside") return undefined;
    let current = true;
    void (standing === "outside" ? Promise.resolve(false) : holds(viewed.view.scope, standing.course)).then((inside) => {
      if (current && !inside) void leaving.current(t("viewas.outside", { place }));
    });
    return () => {
      current = false;
    };
  }, [view, path]);

  if (!viewed) return null;
  const role = roleName(t, viewed.view.role);
  // A place the role is kept out of looks empty: that is what it sees, and the bar says so.
  const kept = viewed.place?.seen === false ? "viewas.unseen" : viewed.place?.enters === false ? "viewas.kept" : null;
  return (
    <Box
      role="region"
      aria-label={t("viewas.bar")}
      sx={{ display: "flex", alignItems: "center", flexWrap: "wrap", columnGap: 1.5, rowGap: 0.5, px: { xs: 2, sm: 3 }, py: 0.75, bgcolor: "warning.container", color: "warning.onContainer" }}
    >
      <Icon name="visibility" size="small" />
      <Typography variant="body2" sx={{ flex: "1 1 14rem", minInlineSize: 0, overflowWrap: "anywhere" }} suppressHydrationWarning>
        <strong>{t("viewas.as", { place, role })}</strong> {kept ? `${t(kept, { role })} ` : null}
        {t("viewas.until", { time: time(viewed.view.expires_at) })}
      </Typography>
      <Button variant="outlined" size="small" icon="close" busy={busy} onClick={() => void leave(t("viewas.left"))} sx={{ color: "inherit", borderColor: "currentColor" }}>
        {t("viewas.leave")}
      </Button>
    </Box>
  );
}
