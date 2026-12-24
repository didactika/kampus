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

/** What a person must meet to open an activity, each condition with whether they meet it now. */

import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";

import { Icon, VisuallyHidden } from "@kampus/ui";

import type { Requirement } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { type Names, requirementText } from "./requirements";

/** One condition, or a group of them under what it asks of them. */
function Item({ node, names, negated = false }: { readonly node: Requirement; readonly names: Names; readonly negated?: boolean }) {
  const { t, date } = useI18n();
  if (node.operator === "not" && node.children[0]) return <Item node={{ ...node.children[0], met: node.met }} names={names} negated={!negated} />;
  const met = (
    <>
      <Icon name={node.met ? "check_circle" : "lock"} size="small" sx={{ color: node.met ? "success.main" : "text.secondary", mt: 0.25 }} />
      <VisuallyHidden>{node.met ? t("activity.met") : t("activity.unmet")}</VisuallyHidden>
    </>
  );
  if (node.operator === "leaf") {
    const words = requirementText(t, node, names, date);
    return (
      <Box component="li" sx={{ display: "flex", gap: 1 }}>
        {met}
        <Typography variant="body2" component="span">
          {negated ? t("activity.needs.not", { condition: words }) : words}
        </Typography>
      </Box>
    );
  }
  // One condition alone needs no words about how it combines.
  if (node.children.length === 1 && !negated) return <Item node={node.children[0]!} names={names} />;
  return (
    <Box component="li" sx={{ display: "flex", gap: 1 }}>
      {met}
      <Box>
        <Typography variant="body2" component="span">
          {t(negated ? `activity.needs.none.${node.operator}` : `activity.needs.${node.operator}`)}
        </Typography>
        <Stack component="ul" spacing={0.75} sx={{ m: 0, mt: 0.75, p: 0, listStyle: "none" }}>
          {node.children.map((child, at) => (
            <Item key={at} node={child} names={names} />
          ))}
        </Stack>
      </Box>
    </Box>
  );
}

/** `<RequirementList requirements={…} names={…} />` */
export function RequirementList({ requirements, names }: { readonly requirements: readonly Requirement[]; readonly names: Names }) {
  const { t } = useI18n();
  return (
    <Alert severity="info" icon={<Icon name="lock" />}>
      <Typography variant="subtitle1" component="p">
        {t("activity.restricted.lead")}
      </Typography>
      <Stack component="ul" spacing={0.75} sx={{ m: 0, mt: 1, p: 0, listStyle: "none" }}>
        {requirements.map((node, at) => (
          <Item key={at} node={node} names={names} />
        ))}
      </Stack>
    </Alert>
  );
}
