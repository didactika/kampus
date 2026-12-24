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

/**
 * What an activity shows, rendered on the server by its type: a material of the core or a plugin. One that fails, now or
 * while its parts arrive, says so in its place and the page around it stays; a type this client does not have says that.
 */

import { Loading } from "@kampus/ui";
import { unstable_rethrow } from "next/navigation";
import { Suspense, type ReactNode } from "react";

import type { ActivityPlugin, ActivityProps } from "../../../host/activity";
import type { Translate } from "../../../i18n/translator";
import { WidgetBoundary, WidgetFailed } from "../../layouts/WidgetBoundary";
import { EmptyState } from "../../shell/EmptyState";

/** `renderActivity(registry, props, t)` */
export async function renderActivity(registry: Readonly<Record<string, ActivityPlugin>>, props: ActivityProps, t: Translate): Promise<ReactNode> {
  const plugin = registry[props.module.type];
  if (!plugin) return <EmptyState icon="extension" message={t("activity.missing")} />;
  try {
    const node = await plugin.render(props);
    return (
      <WidgetBoundary message="activity.failed">
        <Suspense fallback={<Loading label={t("loading")} />}>{node}</Suspense>
      </WidgetBoundary>
    );
  } catch (failure) {
    unstable_rethrow(failure);
    console.error(`the activity ${props.module.type} failed`, failure);
    return <WidgetFailed message="activity.failed" />;
  }
}
