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
 * What a plugin the campus installed shows. The plugin says what there is and the campus draws it with its own
 * components: nothing of a plugin runs in the browser and it brings neither markup nor styles, so it looks and reads as
 * the rest of the campus and cannot pass for it: the plugin it comes from is told beside it. A button or a form calls an
 * action of the plugin, which answers another view, a message or a page of the campus to go to.
 */

import Box from "@mui/material/Box";
import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useEffect, useMemo, useRef, useState } from "react";

import { ScrollRegion, SectionCard, useToast, type ToastTone } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { PluginActed, PluginShown } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { PageHeader } from "../../shell/PageHeader";
import { useAction } from "../../shell/useAction";
import { useViewing } from "../../view-as/Viewing";
import type { Source } from "../place";
import { Elements, Groups } from "./elements";
import { ViewContext, type ViewActions } from "./context";

/** The props of `PluginView`. */
export interface PluginViewProps {
  /** What it shows, as the page read it. */
  readonly shown: PluginShown;
  /** Where its actions are sent. */
  readonly source: Source;
  /** Whether it is a widget, on a card of its own, and not a page. */
  readonly widget?: boolean;
  /** The most its content takes, in pixels, before it scrolls. */
  readonly height?: number;
  /** What the page is called when the view has no title. */
  readonly name?: string;
}

/** How a message of a plugin is told. */
const TOASTS: Readonly<Record<NonNullable<PluginActed["message"]>["tone"], ToastTone>> = { neutral: "info", success: "success", warning: "warning", danger: "danger" };

/** The room of the card of a widget around its content: its padding, its title and the line that says who shows it. */
const CHROME = 120;

/** `<PluginView shown={shown} source={source} widget height={240} />` */
export function PluginView({ shown: read, source, widget = false, height, name }: PluginViewProps) {
  const { t, language, timeZone } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const viewing = useViewing();
  const { busy, run, problems, forget } = useAction({
    words: { "plugins.plugin_failed": t("plugins.view.failed"), "plugins.busy": t("plugins.view.busy") },
    otherwise: t("plugins.view.refused"),
  });
  const [{ shown, turn }, setCurrent] = useState({ shown: read, turn: 0 });
  const [pressed, setPressed] = useState<string | null>(null);

  // The page read again brings what the plugin shows now; the links to its images change each time and say nothing new.
  const known = useRef(JSON.stringify(read.view));
  useEffect(() => {
    const now = JSON.stringify(read.view);
    if (now === known.current) return;
    known.current = now;
    setCurrent((before) => ({ shown: read, turn: before.turn + 1 }));
  }, [read]);

  const actions = useMemo<ViewActions>(
    () => ({
      images: shown.images,
      busy,
      pressed,
      disabled: viewing,
      problems,
      forget,
      press: async ({ action, input }, by) => {
        setPressed(by);
        await run(async () => {
          const body = { [source.at.as]: { ...source.at.value, language, time_zone: timeZone }, input: input ?? null };
          const acted = await browserApi<PluginActed>(`${source.actions}/${encodeURIComponent(action)}`, { method: "POST", body });
          const next = acted.shown;
          if (next) setCurrent((before) => ({ shown: next, turn: before.turn + 1 }));
          if (acted.message) toast(acted.message.text, TOASTS[acted.message.tone]);
          if (acted.go_to) router.push(acted.go_to);
        });
        setPressed(null);
      },
    }),
    [shown.images, busy, pressed, viewing, problems, forget, run, source, language, timeZone, toast, router],
  );

  const { title, body = [] } = shown.view;
  const by = (
    <Typography variant="caption" color="text.secondary" component="p">
      {t("plugins.view.by", { plugin: shown.plugin })}
    </Typography>
  );

  if (widget) {
    const content = (
      <Stack key={turn} spacing={1.5}>
        <Elements body={body} level={3} />
      </Stack>
    );
    const scrolled = height ? (
      <ScrollRegion label={title ?? shown.plugin} tall={Math.max(72, height - CHROME)}>
        {content}
      </ScrollRegion>
    ) : (
      content
    );
    return (
      <ViewContext value={actions}>
        {title ? (
          <SectionCard title={title} dense>
            {scrolled}
            <Box sx={{ mt: 1.5 }}>{by}</Box>
          </SectionCard>
        ) : (
          <Card>
            <CardContent sx={{ p: 2.5, "&:last-child": { pb: 2.5 } }}>
              {scrolled}
              <Box sx={{ mt: 1.5 }}>{by}</Box>
            </CardContent>
          </Card>
        )}
      </ViewContext>
    );
  }
  return (
    <ViewContext value={actions}>
      <PageHeader title={title ?? name ?? shown.plugin} />
      <Stack key={turn} spacing={3}>
        <Groups body={body} level={2} />
      </Stack>
      <Box sx={{ mt: 3 }}>{by}</Box>
    </ViewContext>
  );
}
