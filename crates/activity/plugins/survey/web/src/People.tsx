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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** The people of a survey with names: who answered and when, who is missing, and what each one answered in a dialog. */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useRef, useState } from "react";

import { Button, Icon, ListToolbar, ScrollRegion, SelectField, StatusBadge, VisuallyHidden } from "@kampus/ui";
import { Failure, type Served, useAddress, useI18n, usePagedRead } from "@kampus/web/host/client";

import { ResponseList, UNREAD } from "./ResponseList";
import { EVERYBODY, type Group, peopleAddress, type Respondents, type Survey } from "./survey";

/** The props of `People`. */
export interface PeopleProps {
  readonly module: string;
  readonly survey: Survey;
  /** The first page of the people the address asks for. */
  readonly people: Served<Respondents>;
  readonly groups: readonly Group[];
}

/** `<People module={id} survey={survey} people={{ address, page }} groups={groups} />` */
export function People({ module, survey, people, groups }: PeopleProps) {
  const { t, date } = useI18n();
  const [asked, ask] = useAddress(EVERYBODY);
  const { page, reading, failure, again, pager } = usePagedRead(peopleAddress(module, asked), people);
  const [shown, setShown] = useState<Respondents["items"][number] | null>(null);
  // It keeps what it shows while it closes.
  const last = useRef(shown);
  if (shown) last.current = shown;
  return (
    <Stack spacing={2}>
      <ListToolbar
        search={asked.q}
        onSearch={(q) => ask({ q })}
        searchLabel={t("activity_survey.search")}
        filtersLabel={t("activity_survey.filters")}
        resetLabel={t("activity_survey.filters.reset")}
        activeFilters={Number(asked.show !== EVERYBODY.show) + Number(asked.group !== EVERYBODY.group)}
        onReset={() => ask({ show: EVERYBODY.show, group: EVERYBODY.group })}
        filters={
          <>
            <SelectField label={t("activity_survey.responses")} value={asked.show} onChange={(show) => ask({ show })} options={(["all", "answered", "missing"] as const).map((value) => ({ value, label: t(`activity_survey.show.${value}`) }))} />
            {groups.length ? <SelectField label={t("activity_survey.group")} value={asked.group} onChange={(group) => ask({ group })} options={[{ value: "", label: t("activity_survey.group.all") }, ...groups.map(({ id, name }) => ({ value: id, label: name }))]} /> : null}
          </>
        }
      />
      {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
      <ScrollRegion framed label={t("activity_survey.responses")} busy={reading}>
        <Table size="small" aria-label={t("activity_survey.responses")}>
          <TableHead>
            <TableRow>
              <TableCell>{t("activity_survey.person")}</TableCell>
              <TableCell>{t("activity_survey.responses")}</TableCell>
              <TableCell sx={{ display: { xs: "none", md: "table-cell" } }}>{t("activity_survey.date")}</TableCell>
              <TableCell padding="checkbox">
                <VisuallyHidden>{t("activity_survey.see")}</VisuallyHidden>
              </TableCell>
            </TableRow>
          </TableHead>
          <TableBody>
            {page.items.map((one) => (
              <TableRow key={one.account} hover>
                <TableCell component="th" scope="row">
                  <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1, alignItems: "center" }}>
                    <Typography variant="body2" sx={{ fontWeight: 600 }}>
                      {one.name}
                    </Typography>
                    {one.active ? null : <StatusBadge tone="neutral" label={t("activity_survey.left.course")} />}
                  </Stack>
                </TableCell>
                <TableCell>
                  <StatusBadge tone={one.times ? "success" : "neutral"} label={one.times ? t("activity_survey.times", { n: one.times }) : t("activity_survey.nothing")} />
                </TableCell>
                <TableCell sx={{ display: { xs: "none", md: "table-cell" } }}>
                  <Typography variant="body2" color="text.secondary" suppressHydrationWarning>
                    {one.answered_at ? date(one.answered_at) : ""}
                  </Typography>
                </TableCell>
                <TableCell padding="checkbox">
                  {one.times ? (
                    <Tooltip title={t("activity_survey.see")}>
                      <IconButton size="small" aria-label={t("activity_survey.see.of", { name: one.name })} onClick={() => setShown(one)}>
                        <Icon name="visibility" size="small" />
                      </IconButton>
                    </Tooltip>
                  ) : null}
                </TableCell>
              </TableRow>
            ))}
            {page.items.length === 0 ? (
              <TableRow>
                <TableCell colSpan={4}>
                  <Typography color="text.secondary" sx={{ py: 3, textAlign: "center" }}>
                    {t("activity_survey.none.found")}
                  </Typography>
                </TableCell>
              </TableRow>
            ) : null}
          </TableBody>
        </Table>
      </ScrollRegion>
      {pager}
      <Dialog open={shown !== null} onClose={() => setShown(null)} fullWidth maxWidth="sm">
        <DialogTitle sx={{ overflowWrap: "anywhere" }}>{last.current?.name}</DialogTitle>
        <DialogContent>{last.current ? <ResponseList key={last.current.account} module={module} survey={survey} served={UNREAD} account={last.current.account} /> : null}</DialogContent>
        <DialogActions>
          <Button variant="filled" onClick={() => setShown(null)}>
            {t("activity_survey.close")}
          </Button>
        </DialogActions>
      </Dialog>
    </Stack>
  );
}
