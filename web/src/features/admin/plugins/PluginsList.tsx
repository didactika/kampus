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
 * The plugins of the campus in one list, those it was built with and those installed: first the ones somebody has to
 * look at, then those of each type, found by name and kept by type, state and origin. A package is brought from the head.
 */

import Stack from "@mui/material/Stack";
import Link from "next/link";
import { useMemo, useState } from "react";

import { Button, FilterGroup, ListToolbar, Row, RowList, SectionCard, StatusBadge } from "@kampus/ui";

import type { PluginInfo } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { usePages } from "../../lists/ListPager";
import { useAddress } from "../../lists/useAddress";
import { EmptyState } from "../../shell/EmptyState";
import { PageHeader } from "../../shell/PageHeader";
import { InstallDialog } from "./InstallDialog";
import { PluginShapes } from "./PluginShapes";
import { byType, needsReview, pluginAbout, pluginHref, pluginIcon, pluginName, type Standing, STANDING_TONES, standingOf, typeName, typesName } from "./words";

/** What is asked of the list when nobody asked for anything. */
const EVERY = { q: "", type: "", state: "", origin: "" } as const;

/** The states offered, in the order of the life of a plugin. */
const STANDINGS: readonly Standing[] = ["waiting", "enabled", "disabled", "failing", "stopped"];

/** What a plugin is by each filter. */
const BY = { type: (plugin: PluginInfo) => plugin.type as string, state: (plugin: PluginInfo) => standingOf(plugin) as string, origin: (plugin: PluginInfo) => plugin.kind as string } as const;

/** The values on of a filter, as the address keeps them. */
const chosen = (text: string): readonly string[] => text.split(",").filter(Boolean);

/** A plugin in the list; among those of its type, its type is not told again. */
function PluginRow({ plugin, grouped = false }: { readonly plugin: PluginInfo; readonly grouped?: boolean }) {
  const { t, language } = useI18n();
  const standing = standingOf(plugin);
  const about = pluginAbout(t, language, plugin);
  return (
    <Row
      icon={pluginIcon(plugin)}
      title={
        <Link href={pluginHref(plugin.component)} style={{ color: "inherit" }}>
          {pluginName(t, language, plugin)}
        </Link>
      }
      meta={
        <Stack spacing={0.25}>
          {about ? <span>{about}</span> : null}
          <span>{[...(grouped ? [] : [typeName(t, plugin.type)]), t("plugins.admin.version", { version: plugin.version }), t(`plugins.origin.${plugin.kind}`)].join(" · ")}</span>
        </Stack>
      }
      status={<StatusBadge label={t(`plugins.standing.${standing}`)} tone={STANDING_TONES[standing]} />}
      actions={plugin.waiting ? <StatusBadge label={t("plugins.admin.waiting", { version: plugin.waiting })} tone="info" /> : undefined}
    />
  );
}

/** `<PluginsList plugins={plugins} />` */
export function PluginsList({ plugins }: { readonly plugins: readonly PluginInfo[] }) {
  const { t, language } = useI18n();
  const [asked, ask] = useAddress<keyof typeof EVERY>(EVERY);
  const [installing, setInstalling] = useState(false);
  const order = useMemo(() => {
    const { compare } = new Intl.Collator(language);
    const named = [...plugins].sort((a, b) => compare(pluginName(t, language, a), pluginName(t, language, b)));
    return byType(named).flatMap((group) => group.plugins);
  }, [plugins, t, language]);
  const types = useMemo(() => byType(plugins).map((group) => group.type), [plugins]);
  const on = useMemo(() => ({ type: chosen(asked.type), state: chosen(asked.state), origin: chosen(asked.origin) }), [asked]);
  const found = useMemo(() => {
    const words = asked.q.toLocaleLowerCase(language).split(/\s+/).filter(Boolean);
    return order.filter((plugin) => {
      const text = [pluginName(t, language, plugin), pluginAbout(t, language, plugin), plugin.component, plugin.publisher].join(" ").toLocaleLowerCase(language);
      return words.every((word) => text.includes(word)) && (["type", "state", "origin"] as const).every((filter) => !on[filter].length || on[filter].includes(BY[filter](plugin)));
    });
  }, [order, asked.q, on, t, language]);
  const review = order.filter(needsReview);
  const { shown, pager } = usePages(found);
  const filters = on.type.length + on.state.length + on.origin.length;
  /** The values of a filter that some plugin has, with how many have each. */
  const values = (filter: keyof typeof BY, all: readonly string[], label: (value: string) => string) =>
    all.map((value) => ({ value, label: label(value), count: plugins.filter((plugin) => BY[filter](plugin) === value).length })).filter(({ value, count }) => count > 0 || on[filter].includes(value));

  return (
    <PluginShapes plugins={plugins}>
    <Stack spacing={2.5}>
      <PageHeader
        title={t("admin.page.plugins")}
        lead={t("admin.page.plugins.lead")}
        actions={
          <Button variant="filled" icon="upload" onClick={() => setInstalling(true)}>
            {t("plugins.admin.install")}
          </Button>
        }
      />
      {review.length ? (
        <SectionCard title={t("plugins.admin.review")} lead={t("plugins.admin.review.lead")}>
          <RowList label={t("plugins.admin.review")}>
            {review.map((plugin) => (
              <PluginRow key={plugin.component} plugin={plugin} />
            ))}
          </RowList>
        </SectionCard>
      ) : null}
      <ListToolbar
          search={asked.q}
          onSearch={(q) => ask({ q })}
          searchLabel={t("plugins.admin.search")}
          filtersLabel={t("catalogue.filters")}
          resetLabel={t("catalogue.reset")}
          activeFilters={filters}
          onReset={() => ask({ type: "", state: "", origin: "" })}
          filters={
            <>
              <FilterGroup title={t("plugins.admin.type")} values={values("type", types, (type) => typeName(t, type))} selected={on.type} onChange={(type) => ask({ type: type.join() })} />
              <FilterGroup title={t("plugins.admin.state")} values={values("state", STANDINGS, (state) => t(`plugins.standing.${state}`))} selected={on.state} onChange={(state) => ask({ state: state.join() })} />
              <FilterGroup title={t("plugins.admin.origin")} values={values("origin", ["native", "installed"], (origin) => t(`plugins.origin.${origin}`))} selected={on.origin} onChange={(origin) => ask({ origin: origin.join() })} />
            </>
          }
        />
      {byType(shown).map(({ type, plugins: ofType }) => (
        <SectionCard key={type} title={typesName(t, type)}>
          <RowList label={typesName(t, type)}>
            {ofType.map((plugin) => (
              <PluginRow key={plugin.component} plugin={plugin} grouped />
            ))}
          </RowList>
        </SectionCard>
      ))}
      {shown.length ? null : <EmptyState icon="search" message={t("plugins.admin.none")} />}
      {pager}
      <InstallDialog open={installing} onClose={() => setInstalling(false)} />
    </Stack>
    </PluginShapes>
  );
}
