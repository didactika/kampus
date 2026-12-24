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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * A version that waits: what it asks for in plain words, the riskiest first, why its publisher says it needs it, and
 * the tables it will keep. All of it is granted, which installs or upgrades the plugin, or the version is turned down.
 */

import Alert from "@mui/material/Alert";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";

import { Button, SectionCard } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { PluginDetail } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { useStepUp } from "../../account/StepUp";
import { useAction } from "../../shell/useAction";
import { Capabilities } from "./Capabilities";
import { pluginName } from "./words";

/** `<GrantReview plugin={plugin} next={plugin.next} />` */
export function GrantReview({ plugin, next }: { readonly plugin: PluginDetail; readonly next: NonNullable<PluginDetail["next"]> }) {
  const { t, language, relative } = useI18n();
  const router = useRouter();
  const guard = useStepUp();
  const upgrade = plugin.state !== "waiting";
  const { busy, run } = useAction({
    refresh: true,
    words: {
      "plugins.package_changed": t("plugins.refused.package_changed"),
      "plugins.busy": t("plugins.refused.busy"),
      "plugins.migration_failed": t("plugins.refused.migration_failed"),
      "plugins.name_taken": t("plugins.refused.name_taken"),
      "plugins.publisher_unknown": t("plugins.refused.publisher_unknown"),
      "plugins.unsigned": t("plugins.refused.unsigned"),
      "404": t("plugins.refused.package_changed"),
    },
  });
  const name = pluginName(t, language, plugin);
  const path = `/plugins/installations/${encodeURIComponent(plugin.component)}`;

  const grant = () => run(() => guard(() => browserApi(`${path}/grant`, { method: "PUT", body: { digest: next.digest, capabilities: next.asks.map((a) => a.capability) } })), { done: t(upgrade ? "plugins.admin.upgraded" : "plugins.admin.installed", { name }) });
  const discard = () =>
    run(
      async () => {
        await browserApi(`${path}/waiting`, { method: "DELETE" });
        // A plugin that was never installed is gone with the version that waited.
        if (!upgrade) router.push("/admin/plugins");
      },
      { done: t("plugins.admin.discarded"), refresh: upgrade },
    );

  return (
    <SectionCard
      icon="shield"
      title={t(upgrade ? "plugins.admin.review.upgrade" : "plugins.admin.review.install", { version: next.version })}
      lead={<span suppressHydrationWarning>{t("plugins.admin.review.uploaded", { when: relative(next.uploaded_at) })}</span>}
    >
      <Stack spacing={2.5}>
        {next.signed ? null : <Alert severity="warning">{t("plugins.admin.unsigned")}</Alert>}
        <Stack spacing={1}>
          <Typography variant="subtitle2" component="h3">
            {next.asks.length ? t("plugins.admin.asks") : t("plugins.admin.asks.none")}
          </Typography>
          {next.asks.length ? <Capabilities label={t("plugins.admin.asks")} asked={next.asks} compared={upgrade} /> : null}
        </Stack>
        {next.tables.length ? <Typography variant="body2">{t("plugins.admin.tables.new", { n: next.tables.length })}</Typography> : null}
        <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1 }}>
          <Button variant="filled" icon="check" busy={busy} onClick={() => void grant()}>
            {t(upgrade ? "plugins.admin.grant.upgrade" : "plugins.admin.grant.install")}
          </Button>
          <Button variant="text" tone="danger" disabled={busy} onClick={() => void discard()}>
            {t("plugins.admin.discard")}
          </Button>
        </Stack>
      </Stack>
    </SectionCard>
  );
}
