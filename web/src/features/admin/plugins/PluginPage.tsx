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
 * A plugin of the campus: what waits to be granted, what it is, what it may do, what it keeps and the pages it has, and
 * how it failed in a tab of its own; it is enabled, disabled, upgraded with another package and removed from its head.
 * One built with the campus is only looked at: it changes with the releases of the campus.
 */

import Alert from "@mui/material/Alert";
import MuiLink from "@mui/material/Link";
import Stack from "@mui/material/Stack";
import Link from "next/link";
import { useState } from "react";

import { Button, FactList, IconTile, SectionCard, StatusBadge } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { PluginDetail, PluginFailurePage } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { textOr } from "../../../i18n/translator";
import { StepUpProvider } from "../../account/StepUp";
import { sizeText } from "../../files/upload";
import { ItemMenu } from "../../shell/ItemMenu";
import { PageHeader } from "../../shell/PageHeader";
import { PageTabs } from "../../shell/PageTabs";
import { useAction } from "../../shell/useAction";
import { settingsHref } from "../sections";
import { Technical } from "../system/Technical";
import { Capabilities } from "./Capabilities";
import { GrantReview } from "./GrantReview";
import { InstallDialog } from "./InstallDialog";
import { PluginFailures } from "./PluginFailures";
import { PluginShapes } from "./PluginShapes";
import { RemoveDialog } from "./RemoveDialog";
import { pluginAbout, pluginHref, pluginIcon, pluginName, STANDING_TONES, standingOf, typeName } from "./words";

/** The parts of the page. */
export type PluginTab = "about" | "failures";

/** The props of `PluginPage`. */
export interface PluginPageProps {
  readonly plugin: PluginDetail;
  readonly tab: PluginTab;
  /** The first page of its failures, on their tab, and where the server read it. */
  readonly failures?: { readonly address: string; readonly page: PluginFailurePage } | null;
}

/** The address of a page of a local plugin. */
function pageHref(component: string, page: string): string {
  const base = `/local/${encodeURIComponent(component.replace(/^local_/, ""))}`;
  return page === "index" ? base : `${base}/${encodeURIComponent(page)}`;
}

/** What is wrong with a plugin, told before anything else of it. */
function Trouble({ plugin }: { readonly plugin: PluginDetail }) {
  const { t } = useI18n();
  if (plugin.kind === "native") return plugin.problem ? <Alert severity="warning">{t("plugins.admin.taken")}</Alert> : null;
  const standing = standingOf(plugin);
  if (standing === "failing") return <Alert severity="error">{t("plugins.admin.failing")}</Alert>;
  if (standing !== "stopped") return null;
  return (
    <Alert severity="error">
      <Stack spacing={0.5}>
        <span>{t("plugins.admin.stopped")}</span>
        <Technical label={t("plugins.admin.detail")} text={plugin.problem ?? ""} />
      </Stack>
    </Alert>
  );
}

/** What there is to know of a plugin. */
function About({ plugin }: { readonly plugin: PluginDetail }) {
  const { t, date, number, language } = useI18n();
  const installed = plugin.kind === "installed";
  const name = pluginName(t, language, plugin);
  const running = standingOf(plugin) === "enabled";
  return (
    <>
      <SectionCard title={t("plugins.admin.about")}>
        <FactList
          facts={[
            { label: t("plugins.admin.type"), value: typeName(t, plugin.type) },
            { label: t("plugins.admin.fact.version"), value: plugin.version },
            { label: t("plugins.admin.origin"), value: t(`plugins.origin.${plugin.kind}`) },
            plugin.publisher !== null && { label: t("plugins.admin.fact.publisher"), value: <>{plugin.publisher} · {t(plugin.signed ? "plugins.admin.signed" : "plugins.admin.notsigned")}</> },
            { label: t("plugins.admin.fact.license"), value: plugin.license },
            plugin.homepage !== null && {
              label: t("plugins.admin.fact.homepage"),
              value: (
                <MuiLink href={plugin.homepage} target="_blank" rel="noopener noreferrer nofollow">
                  {plugin.homepage}
                </MuiLink>
              ),
            },
            plugin.installed_at !== null && { label: t("plugins.admin.fact.installed"), value: <span suppressHydrationWarning>{date(plugin.installed_at)}</span> },
            { label: t("plugins.admin.fact.code"), value: plugin.component },
          ]}
        />
      </SectionCard>
      {installed && plugin.state !== "waiting" ? (
        <SectionCard title={t("plugins.admin.may")} lead={plugin.granted.length ? undefined : t("plugins.admin.may.none")}>
          {plugin.granted.length ? <Capabilities label={t("plugins.admin.may")} asked={plugin.granted} /> : null}
        </SectionCard>
      ) : null}
      {(installed && plugin.state !== "waiting") || plugin.tables.length ? (
        <SectionCard title={t("plugins.admin.keeps")} lead={t("plugins.admin.keeps.lead")}>
          <FactList
            facts={[
              { label: t("plugins.admin.tables"), value: plugin.tables.length ? t("plugins.admin.tables.size", { n: plugin.tables.length, size: sizeText(plugin.bytes, language) }) : t("plugins.admin.nothing") },
              { label: t("plugins.admin.files"), value: plugin.files ? number(plugin.files) : t("plugins.admin.nothing") },
            ]}
          />
        </SectionCard>
      ) : null}
      {plugin.pages.length && running ? (
        <SectionCard title={t("plugins.admin.pages")} lead={t("plugins.admin.pages.lead")}>
          <FactList
            facts={plugin.pages.map((page) => {
              const href = pageHref(plugin.component, page);
              return {
                label: textOr(t, `${plugin.component}.page.${page}`, page === "index" ? name : page),
                value: (
                  <MuiLink component={Link} href={href}>
                    {href}
                  </MuiLink>
                ),
              };
            })}
          />
        </SectionCard>
      ) : null}
    </>
  );
}

/** `<PluginPage plugin={plugin} tab="about" />` */
export function PluginPage(props: PluginPageProps) {
  return (
    <StepUpProvider>
      <PluginShapes plugins={[props.plugin]}>
        <Plugin {...props} />
      </PluginShapes>
    </StepUpProvider>
  );
}

/** The page inside what it needs around. */
function Plugin({ plugin, tab, failures }: PluginPageProps) {
  const { t, language } = useI18n();
  const { busy, run } = useAction({ refresh: true, words: { "plugins.busy": t("plugins.refused.busy"), "plugins.name_taken": t("plugins.refused.name_taken") } });
  const [installing, setInstalling] = useState(false);
  const [removing, setRemoving] = useState(false);
  const name = pluginName(t, language, plugin);
  const standing = standingOf(plugin);
  const installed = plugin.kind === "installed";
  const granted = installed && plugin.state !== "waiting";
  // What an installed one of the same name left behind is removed from the page of the one that took its place.
  const removable = granted || (!installed && plugin.problem !== null);
  const enable = (on: boolean) => run(() => browserApi(`/plugins/installations/${encodeURIComponent(plugin.component)}/enabled`, { method: on ? "PUT" : "DELETE" }), { done: t(on ? "plugins.admin.enabled" : "plugins.admin.disabled", { name }) });

  return (
    <Stack spacing={3}>
      <PageHeader
        back={{ href: "/admin/plugins", label: t("admin.page.plugins") }}
        title={name}
        lead={pluginAbout(t, language, plugin)}
        leading={<IconTile name={pluginIcon(plugin)} size="large" />}
        meta={<StatusBadge label={t(`plugins.standing.${standing}`)} tone={STANDING_TONES[standing]} />}
        actions={
          <>
            {plugin.settings && standing === "enabled" ? (
              <Button variant="tonal" icon="tune" href={settingsHref(plugin.component)}>
                {t("plugins.admin.settings")}
              </Button>
            ) : null}
            {granted ? (
              <Button variant={plugin.state === "enabled" ? "outlined" : "filled"} icon={plugin.state === "enabled" ? "pause_circle" : "play_circle"} busy={busy} onClick={() => void enable(plugin.state !== "enabled")}>
                {t(plugin.state === "enabled" ? "plugins.admin.disable" : "plugins.admin.enable")}
              </Button>
            ) : null}
            <ItemMenu
              label={t("plugins.admin.more", { name })}
              actions={[
                installed && { label: t("plugins.admin.upgrade"), icon: "upload", onSelect: () => setInstalling(true) },
                removable && { label: t(installed ? "plugins.admin.remove" : "plugins.admin.remove.left"), icon: "delete", danger: true, onSelect: () => setRemoving(true) },
              ]}
            />
          </>
        }
        tabs={
          granted ? (
            <PageTabs
              base={pluginHref(plugin.component)}
              tab={tab}
              label={name}
              tabs={[
                { id: "about", label: t("plugins.admin.tab.about"), icon: "info" },
                { id: "failures", label: plugin.failures ? t("plugins.admin.tab.failures.count", { n: plugin.failures }) : t("plugins.admin.tab.failures"), icon: "error" },
              ]}
            />
          ) : undefined
        }
      />
      <Trouble plugin={plugin} />
      {tab === "failures" && failures ? (
        <PluginFailures component={plugin.component} {...failures} />
      ) : (
        <>
          {plugin.next ? <GrantReview plugin={plugin} next={plugin.next} /> : null}
          <About plugin={plugin} />
        </>
      )}
      <InstallDialog open={installing} onClose={() => setInstalling(false)} upgrade />
      <RemoveDialog open={removing} plugin={plugin} name={name} onClose={() => setRemoving(false)} />
    </Stack>
  );
}
