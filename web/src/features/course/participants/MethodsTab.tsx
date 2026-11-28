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

/** The ways into a course: each with its method, its role and whether it is on; added, changed, synchronised or deleted. */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ConfirmDialog, RowList, Row, SectionCard, StatusBadge, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { InstanceDialog } from "./InstanceDialog";
import type { InstanceView, ParticipantView, RoleChoice } from "./types";

/** `<MethodsTab course={id} instances={instances} participants={list} roles={roles} groups={systemGroups} />` */
export function MethodsTab({ course, instances, participants, roles, groups }: { readonly course: string; readonly instances: readonly InstanceView[]; readonly participants: readonly ParticipantView[]; readonly roles: readonly RoleChoice[]; readonly groups: readonly { readonly id: string; readonly name: string }[] }) {
  const { t } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [editing, setEditing] = useState<InstanceView | null | undefined>(undefined);
  const [removing, setRemoving] = useState<InstanceView | null>(null);
  const [busy, setBusy] = useState(false);
  const roleName = new Map(roles.map((r) => [r.id, r.name]));

  async function act(run: () => Promise<unknown>, done: string) {
    setBusy(true);
    try {
      await run();
      toast(done, "success");
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  return (
    <SectionCard
      title={t("participants.methods")}
      lead={t("participants.methods.lead")}
      actions={
        <Button variant="filled" icon="add" onClick={() => setEditing(null)}>
          {t("participants.method.add")}
        </Button>
      }
    >
      {instances.length ? (
        <RowList label={t("participants.methods")}>
          {instances.map((instance) => {
            const count = participants.filter((p) => p.instance === instance.id).length;
            return (
              <Row
                key={instance.id}
                icon={instance.method === "self" ? "how_to_reg" : instance.method === "system_group" ? "diversity_3" : "person_add"}
                title={instance.name}
                meta={
                  <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
                    <span>{t(`participants.method.${instance.method}`)}</span>
                    <span>{roleName.get(instance.role) ?? ""}</span>
                    <span>{t("participants.method.count", { n: count })}</span>
                    {instance.enabled ? null : <StatusBadge label={t("participants.method.off")} tone="neutral" />}
                    {instance.has_key ? <StatusBadge label={t("participants.method.keyed")} tone="info" /> : null}
                    {instance.requires_approval ? <StatusBadge label={t("participants.method.approved")} tone="info" /> : null}
                  </Stack>
                }
                actions={
                  <Stack direction="row" spacing={0.5}>
                    {instance.method === "system_group" ? (
                      <Button variant="text" size="small" icon="sync" busy={busy} onClick={() => void act(() => browserApi(`/enrol/enrolment-instances/${instance.id}/sync`, { method: "POST" }), t("participants.method.synced"))}>
                        {t("participants.method.sync")}
                      </Button>
                    ) : null}
                    <Button variant="text" size="small" icon="edit" onClick={() => setEditing(instance)}>
                      {t("participants.edit")}
                    </Button>
                    <Button variant="text" size="small" tone="danger" icon="delete" onClick={() => setRemoving(instance)}>
                      {t("participants.method.delete")}
                    </Button>
                  </Stack>
                }
              />
            );
          })}
        </RowList>
      ) : (
        <Typography color="text.secondary">{t("participants.methods.none")}</Typography>
      )}
      <InstanceDialog
        course={course}
        instance={editing}
        roles={roles}
        groups={groups}
        onClose={() => setEditing(undefined)}
        onDone={() => {
          setEditing(undefined);
          router.refresh();
        }}
      />
      <ConfirmDialog
        open={removing !== null}
        title={t("participants.method.delete.title", { name: removing?.name ?? "" })}
        confirmLabel={t("participants.method.delete")}
        cancelLabel={t("changes.discard")}
        tone="danger"
        busy={busy}
        onConfirm={() => {
          const instance = removing;
          setRemoving(null);
          if (instance) void act(() => browserApi(`/enrol/enrolment-instances/${instance.id}`, { method: "DELETE", headers: { "If-Match": `"${instance.version}"` } }), t("participants.method.deleted"));
        }}
        onClose={() => setRemoving(null)}
      >
        {t("participants.method.delete.lead")}
      </ConfirmDialog>
    </SectionCard>
  );
}
