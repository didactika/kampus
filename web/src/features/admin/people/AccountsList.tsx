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
 * The accounts of the campus: found by username or email, kept by status and kind, a page at a time. Rows are chosen
 * to change their status together; a row opens its account; a person is invited from the head of the page.
 */

import Avatar from "@mui/material/Avatar";
import Box from "@mui/material/Box";
import Checkbox from "@mui/material/Checkbox";
import IconButton from "@mui/material/IconButton";
import InputAdornment from "@mui/material/InputAdornment";
import ListItemIcon from "@mui/material/ListItemIcon";
import Menu from "@mui/material/Menu";
import MenuItem from "@mui/material/MenuItem";
import Stack from "@mui/material/Stack";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useRef, useState } from "react";

import { Button, ConfirmDialog, Icon, PillSelect, SelectionBar, StatusBadge, TextField, useToast } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import type { Me } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { useAddress } from "../../lists/useAddress";
import { Failure } from "../../shell/Failure";
import { FormDialog } from "../../shell/FormDialog";
import { PageHeader } from "../../shell/PageHeader";
import { useAction } from "../../shell/useAction";
import { useRead, useSettled } from "../../shell/useRead";
import { BulkGrantDialog, type BulkGrant } from "./BulkGrantDialog";
import { InviteManyDialog } from "./InviteManyDialog";
import { accountsAddress, EVERYONE, type AccountsAsked } from "./query";
import { ServiceAccountDialog } from "./ServiceAccountDialog";
import { STATUSES, type Transition, accountName, initials, statusName, statusTone } from "./words";

/** The most accounts the server changes the status of at once. */
const AT_ONCE = 200;

/** A page of accounts as the server answers it. */
interface AccountPage {
  readonly items: readonly Me[];
  readonly next: string | null;
}

/** The props of `AccountsList`. */
export interface AccountsListProps {
  readonly campus: string;
  /** The first page, and where the server read it. */
  readonly address: string;
  readonly first: AccountPage;
}

/** `<AccountsList campus={campus} address={address} first={page} />` */
export function AccountsList({ campus, address: served, first }: AccountsListProps) {
  const { t, relative } = useI18n();
  const toast = useToast();
  const router = useRouter();
  const { busy, run } = useAction();
  const [asked, ask] = useAddress<keyof AccountsAsked>(EVERYONE);
  const [chosen, setChosen] = useState<ReadonlySet<string>>(new Set());
  const [confirm, setConfirm] = useState<Transition | null>(null);
  const [inviting, setInviting] = useState(false);
  const [menu, setMenu] = useState<HTMLElement | null>(null);
  const [many, setMany] = useState(false);
  const [service, setService] = useState(false);
  const [giving, setGiving] = useState<BulkGrant | null>(null);
  const [creating, setCreating] = useState(false);
  /** Whether something changed since the server read the page, whose accounts are then read again. */
  const [changed, setChanged] = useState(false);
  /** The pages after the first one, which they follow. */
  const [further, setFurther] = useState<{ readonly of: AccountPage; readonly items: readonly Me[]; readonly next: string | null } | null>(null);

  const q = useSettled(asked.q);
  const address = accountsAddress(campus, { ...asked, q });
  const { data, reading, failure, again } = useRead<AccountPage>(address === served && !changed ? null : address);
  const last = useRef(first);
  const answer = address === served && !changed ? first : data;
  if (answer) last.current = answer;
  const head = last.current;
  const more = further?.of === head ? further : null;
  const rows = more ? [...head.items, ...more.items] : head.items;
  const next = more ? more.next : head.next;
  // Only the accounts that show count as chosen, so nothing is changed out of sight.
  const here = rows.filter((row) => chosen.has(row.id));

  const readMore = () =>
    run(async () => {
      const page = await browserApi<AccountPage>(accountsAddress(campus, { ...asked, q }, next ?? undefined));
      setFurther({ of: head, items: [...(more?.items ?? []), ...page.items], next: page.next });
    });

  /** Reads the accounts again, as the search and the filters ask. */
  const reload = () => {
    if (changed) again();
    else setChanged(true);
  };

  const apply = (to: Transition) =>
    run(async () => {
      const outcomes: { readonly account: string; readonly problem: string | null }[] = [];
      for (let from = 0; from < here.length; from += AT_ONCE) {
        const accounts = here.slice(from, from + AT_ONCE).map((row) => row.id);
        outcomes.push(...(await browserApi<typeof outcomes>(`/identity/campuses/${campus}/accounts/transitions`, { method: "POST", body: { accounts, to, reason: "" } })));
      }
      const failed = outcomes.filter((o) => o.problem).map((o) => o.account);
      toast(failed.length ? t("admin.people.bulk.partial", { n: failed.length }) : t("admin.people.bulk.done", { n: outcomes.length }), failed.length ? "danger" : "success");
      setChosen(new Set(failed));
      setConfirm(null);
      reload();
    });

  const all = rows.length > 0 && here.length === rows.length;
  const toggle = (id: string) =>
    setChosen((current) => {
      const nextSet = new Set(current);
      if (nextSet.has(id)) nextSet.delete(id);
      else nextSet.add(id);
      return nextSet;
    });

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={t("admin.page.people")}
        lead={t("admin.page.people.lead")}
        actions={
          <Stack direction="row" spacing={1}>
            <Button variant="outlined" icon="mail" onClick={() => setInviting(true)}>
              {t("admin.people.invite")}
            </Button>
            <Button variant="filled" icon="add" onClick={() => setCreating(true)}>
              {t("admin.people.create")}
            </Button>
            <Tooltip title={t("admin.people.more")}>
              <IconButton aria-label={t("admin.people.more")} aria-haspopup="menu" onClick={(event) => setMenu(event.currentTarget)}>
                <Icon name="more_vert" />
              </IconButton>
            </Tooltip>
            <Menu anchorEl={menu} open={menu !== null} onClose={() => setMenu(null)}>
              <MenuItem
                onClick={() => {
                  setMenu(null);
                  setMany(true);
                }}
              >
                <ListItemIcon>
                  <Icon name="group_add" size="small" />
                </ListItemIcon>
                {t("admin.people.many")}
              </MenuItem>
              <MenuItem
                onClick={() => {
                  setMenu(null);
                  setService(true);
                }}
              >
                <ListItemIcon>
                  <Icon name="smart_toy" size="small" />
                </ListItemIcon>
                {t("admin.people.service")}
              </MenuItem>
            </Menu>
          </Stack>
        }
      />
      <Stack direction={{ xs: "column", md: "row" }} spacing={1.5} sx={{ alignItems: { md: "flex-end" } }}>
        <TextField
          label={t("admin.people.search")}
          type="search"
          width="medium"
          value={asked.q}
          onChange={(event) => ask({ q: event.target.value })}
          startAdornment={
            <InputAdornment position="start">
              <Icon name="search" size="small" />
            </InputAdornment>
          }
        />
        <PillSelect
          label={t("admin.people.status")}
          icon="filter_list"
          value={asked.status}
          onChange={(status) => ask({ status })}
          options={[{ value: "all", label: t("admin.people.status.all") }, ...STATUSES.map((s) => ({ value: s, label: statusName(t, s) }))]}
        />
        <PillSelect
          label={t("admin.people.kind")}
          icon="person"
          value={asked.kind}
          onChange={(kind) => ask({ kind })}
          options={[
            { value: "all", label: t("admin.people.kind.all") },
            { value: "person", label: t("admin.people.kind.person") },
            { value: "service", label: t("admin.people.kind.service") },
          ]}
        />
      </Stack>
      <SelectionBar count={here.length} label={t("admin.people.bulk")} message={t("admin.people.chosen", { n: here.length })} clearLabel={t("admin.people.unchoose")} onClear={() => setChosen(new Set())}>
        <Button variant="tonal" icon="block" busy={busy} onClick={() => void apply("suspended")}>
          {t("admin.people.to.suspended")}
        </Button>
        <Button variant="tonal" icon="check_circle" busy={busy} onClick={() => void apply("active")}>
          {t("admin.people.to.active")}
        </Button>
        <Button variant="tonal" icon="diversity_3" busy={busy} onClick={() => setGiving("group")}>
          {t("admin.people.give.group")}
        </Button>
        <Button variant="tonal" icon="shield" busy={busy} onClick={() => setGiving("role")}>
          {t("admin.people.give.role")}
        </Button>
        <Button variant="tonal" tone="danger" icon="delete" busy={busy} onClick={() => setConfirm("deletion_scheduled")}>
          {t("admin.people.to.deletion_scheduled")}
        </Button>
      </SelectionBar>
      {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
      <Box sx={{ border: 1, borderColor: "divider", borderRadius: 3, overflowX: "auto", bgcolor: "background.paper" }}>
        <Table size="small" aria-label={t("admin.page.people")} aria-busy={reading}>
          <TableHead>
            <TableRow>
              <TableCell padding="checkbox">
                <Checkbox
                  checked={all}
                  indeterminate={here.length > 0 && !all}
                  onChange={() => setChosen(all ? new Set() : new Set(rows.map((r) => r.id)))}
                  slotProps={{ input: { "aria-label": t("admin.people.choose.all") } }}
                />
              </TableCell>
              <TableCell>{t("admin.people.person")}</TableCell>
              <TableCell>{t("admin.people.status")}</TableCell>
              <TableCell sx={{ display: { xs: "none", md: "table-cell" } }}>{t("admin.people.kind")}</TableCell>
              <TableCell sx={{ display: { xs: "none", sm: "table-cell" } }}>{t("admin.people.last")}</TableCell>
            </TableRow>
          </TableHead>
          <TableBody>
            {rows.map((account) => (
              <TableRow key={account.id} hover selected={chosen.has(account.id)}>
                <TableCell padding="checkbox">
                  <Checkbox checked={chosen.has(account.id)} onChange={() => toggle(account.id)} slotProps={{ input: { "aria-label": t("admin.people.choose", { name: accountName(account) }) } }} />
                </TableCell>
                <TableCell>
                  <Stack direction="row" spacing={1.5} sx={{ alignItems: "center", minInlineSize: 0 }}>
                    <Avatar sx={{ inlineSize: 32, blockSize: 32, fontSize: "0.8125rem", bgcolor: "primary.main" }}>{initials(account)}</Avatar>
                    <Box sx={{ minInlineSize: 0 }}>
                      <Typography component={Link} href={`/admin/people/${account.id}`} variant="body2" sx={{ fontWeight: 600, color: "text.primary", textDecoration: "none", "&:hover": { textDecoration: "underline" } }}>
                        {accountName(account)}
                      </Typography>
                      {account.email && account.email !== accountName(account) ? (
                        <Typography variant="caption" color="text.secondary" component="div" noWrap>
                          {account.email}
                        </Typography>
                      ) : null}
                    </Box>
                  </Stack>
                </TableCell>
                <TableCell>
                  <StatusBadge label={statusName(t, account.status)} tone={statusTone(account.status)} />
                </TableCell>
                <TableCell sx={{ display: { xs: "none", md: "table-cell" } }}>
                  <Typography variant="body2" color="text.secondary">
                    {t(`admin.people.kind.${account.kind}`)}
                  </Typography>
                </TableCell>
                <TableCell sx={{ display: { xs: "none", sm: "table-cell" } }}>
                  <Typography variant="body2" color="text.secondary" suppressHydrationWarning>
                    {account.last_sign_in_at ? relative(account.last_sign_in_at) : t("admin.people.never")}
                  </Typography>
                </TableCell>
              </TableRow>
            ))}
            {rows.length === 0 ? (
              <TableRow>
                <TableCell colSpan={5}>
                  <Typography color="text.secondary" sx={{ py: 3, textAlign: "center" }} role="status">
                    {t("admin.people.none")}
                  </Typography>
                </TableCell>
              </TableRow>
            ) : null}
          </TableBody>
        </Table>
      </Box>
      {next ? (
        <Box sx={{ textAlign: "center" }}>
          <Button variant="outlined" icon="keyboard_arrow_down" busy={busy} onClick={() => void readMore()}>
            {t("admin.people.more")}
          </Button>
        </Box>
      ) : null}
      <ConfirmDialog
        open={confirm !== null}
        title={t("admin.people.delete.title", { n: here.length })}
        confirmLabel={t("admin.people.to.deletion_scheduled")}
        cancelLabel={t("action.cancel")}
        busy={busy}
        onConfirm={() => void apply("deletion_scheduled")}
        onClose={() => setConfirm(null)}
      >
        {t("admin.people.delete.lead")}
      </ConfirmDialog>
      <CreateDialog campus={campus} open={creating} onClose={() => setCreating(false)} onDone={(id) => router.push(`/admin/people/${id}`)} />
      <InviteDialog campus={campus} open={inviting} onClose={() => setInviting(false)} onDone={(id) => router.push(`/admin/people/${id}`)} />
      <BulkGrantDialog
        campus={campus}
        what={giving}
        accounts={here.map((row) => row.id)}
        onClose={() => setGiving(null)}
        onDone={() => {
          setGiving(null);
          setChosen(new Set());
        }}
      />
      <InviteManyDialog campus={campus} open={many} onClose={() => setMany(false)} onDone={reload} />
      <ServiceAccountDialog campus={campus} open={service} onClose={() => setService(false)} onDone={(id) => router.push(`/admin/people/${id}?tab=tokens`)} />
    </Stack>
  );
}

/** Invites a person by email, with a username when it should not be the email. */
function InviteDialog({ campus, open, onClose, onDone }: { readonly campus: string; readonly open: boolean; readonly onClose: () => void; readonly onDone: (id: string) => void }) {
  const { t } = useI18n();
  const { busy, run, problems, forget } = useAction({ otherwise: t("admin.people.invite.failed") });
  const [email, setEmail] = useState("");
  const [username, setUsername] = useState("");
  const invite = () =>
    run(async () => onDone((await browserApi<{ readonly id: string }>(`/identity/campuses/${campus}/accounts`, { method: "POST", body: { email: email.trim(), username: username.trim() || null } })).id), { done: t("admin.people.invited") });
  return (
    <FormDialog open={open} title={t("admin.people.invite")} lead={t("admin.people.invite.lead")} submit={t("admin.people.invite.send")} icon="mail" busy={busy} maxWidth="xs" ready={email.includes("@")} onSubmit={() => void invite()} onClose={onClose}>
      <TextField label={t("admin.people.email")} type="email" required autoFocus value={email} error={problems["email"]} onChange={(event) => (forget("email"), setEmail(event.target.value))} />
      <TextField label={t("admin.people.username")} hint={t("admin.people.username.hint")} value={username} error={problems["username"]} onChange={(event) => (forget("username"), setUsername(event.target.value))} />
    </FormDialog>
  );
}

/** Creates a person active at once, with the password chosen for them and their names. */
function CreateDialog({ campus, open, onClose, onDone }: { readonly campus: string; readonly open: boolean; readonly onClose: () => void; readonly onDone: (id: string) => void }) {
  const { t } = useI18n();
  const toast = useToast();
  const { busy, run, problems, forget } = useAction({ otherwise: t("admin.people.create.failed") });
  const [fields, setFields] = useState({ given: "", family: "", username: "", email: "", password: "" });
  const set = (field: keyof typeof fields, value: string) => {
    forget(field);
    setFields((current) => ({ ...current, [field]: value }));
  };
  /** Writes the names of the account just made. */
  async function name(id: string) {
    const profile = await browserApi<{ readonly version: number; readonly language_code: string | null; readonly time_zone: string | null }>(`/users/accounts/${id}/profile`);
    await browserApi(`/users/accounts/${id}/profile`, {
      method: "PUT",
      headers: versioned(profile.version),
      body: { given_name: fields.given.trim() || null, family_name: fields.family.trim() || null, display_name: null, language_code: profile.language_code, time_zone: profile.time_zone },
    });
  }
  const create = () =>
    run(async () => {
      const made = await browserApi<{ readonly id: string }>(`/identity/campuses/${campus}/accounts`, { method: "POST", body: { email: fields.email.trim(), username: fields.username.trim() || null, password: fields.password } });
      // The account is made by now: if its names cannot be written it is opened all the same, to write them there.
      const named = !(fields.given.trim() || fields.family.trim()) || (await name(made.id).then(() => true, () => false));
      toast(named ? t("admin.people.created") : t("admin.people.created.unnamed"), named ? "success" : "warning");
      onDone(made.id);
    });
  return (
    <FormDialog open={open} title={t("admin.people.create")} lead={t("admin.people.create.lead")} submit={t("admin.people.create")} icon="add" busy={busy} ready={fields.email.includes("@") && Boolean(fields.password)} onSubmit={() => void create()} onClose={onClose}>
      <Stack direction={{ xs: "column", sm: "row" }} spacing={2}>
        <TextField label={t("admin.people.field.given_name")} autoFocus value={fields.given} onChange={(event) => set("given", event.target.value)} />
        <TextField label={t("admin.people.field.family_name")} value={fields.family} onChange={(event) => set("family", event.target.value)} />
      </Stack>
      <TextField label={t("admin.people.email")} type="email" required value={fields.email} error={problems["email"]} onChange={(event) => set("email", event.target.value)} />
      <TextField label={t("admin.people.username")} hint={t("admin.people.username.hint")} width="medium" value={fields.username} error={problems["username"]} onChange={(event) => set("username", event.target.value)} />
      <TextField label={t("admin.people.password")} type="password" required width="medium" hint={t("admin.people.password.hint")} autoComplete="new-password" value={fields.password} error={problems["password"]} onChange={(event) => set("password", event.target.value)} />
    </FormDialog>
  );
}
