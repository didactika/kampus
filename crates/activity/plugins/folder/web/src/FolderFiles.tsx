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
// @package   kampus-activity-folder
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * The files of a folder in their folders: each opens in a tab of its own, and all are downloaded in one file when the
 * folder offers it. Whoever keeps the files adds, moves, renames and deletes them here, where everybody sees them.
 */

import Box from "@mui/material/Box";
import ButtonBase from "@mui/material/ButtonBase";
import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useMemo, useState } from "react";

import type { Schema } from "@kampus/sdk";
import { Button, ConfirmDialog, Icon } from "@kampus/ui";
import { browserApi, EmptyState, ItemMenu, signedUrl, sizeText, useAction, useI18n } from "@kampus/web/host/client";

import { AddFiles, NameDialog, PlaceDialog } from "./FolderDialogs";
import { type Branch, type Entry, folderOf, iconOf, nameOf, placesFor, treeOf } from "./tree";

/** The props of `FolderFiles`. */
export interface FolderFilesProps {
  readonly module: string;
  /** The scope of the course module, where its files are sent. */
  readonly scope: string;
  readonly folder: Schema<"ActivityFolderFolder">;
}

/** What is being done with the folder. */
type Doing = { readonly what: "add" | "create"; readonly folder: string } | { readonly what: "rename" | "move" | "delete"; readonly entry: Entry } | null;

/** `<FolderFiles module={id} scope={scope} folder={folder} />` */
export function FolderFiles({ module, scope, folder }: FolderFilesProps) {
  const { t, language } = useI18n();
  const { entries, manages } = folder;
  const { busy, refreshing, run, problems, forget } = useAction({
    refresh: true,
    words: {
      "activity_folder.name_taken": t("activity_folder.failed.taken"),
      "activity_folder.not_a_folder": t("activity_folder.failed.taken"),
      "activity_folder.too_many": t("activity_folder.failed.many"),
    },
  });
  const [doing, setDoing] = useState<Doing>(null);
  const [turned, setTurned] = useState<ReadonlySet<string>>(new Set());
  const tree = useMemo(() => treeOf(entries, language), [entries, language]);
  const files = entries.filter((one) => one.file).length;
  const base = `/activity_folder/folders/${module}`;

  const close = () => {
    forget();
    setDoing(null);
  };
  const turn = (id: string) => setTurned((known) => new Set(known.has(id) ? [...known].filter((one) => one !== id) : [...known, id]));
  const open = (file: string) => void run(async () => void window.open(await signedUrl(file), "_blank", "noopener"), { refresh: false });
  const change = async (entry: Entry, path: string) => {
    if (await run(() => browserApi(`${base}/entries/${entry.id}`, { method: "PUT", body: { path } }))) close();
  };
  const create = async (inside: string, name: string) => {
    if (await run(() => browserApi(`${base}/entries`, { method: "POST", body: { folder: inside, name } }))) close();
  };
  const remove = async (entry: Entry) => {
    if (await run(() => browserApi(`${base}/entries/${entry.id}`, { method: "DELETE" }), { done: t("activity_folder.deleted") })) close();
  };
  const within = (path: string, name: string) => (path ? `${path}/${name}` : name);

  const row = ({ entry, name, inside }: Branch) => {
    const shown = folder.expanded !== turned.has(entry.id);
    return (
      <Box component="li" key={entry.id}>
        <Stack direction="row" sx={{ alignItems: "center", gap: 0.5, borderRadius: "var(--k-shape-borderRadius)", "&:hover": { bgcolor: "action.hover" } }}>
          <ButtonBase
            onClick={() => (entry.file ? open(entry.file) : turn(entry.id))}
            {...(entry.file ? {} : { "aria-expanded": shown })}
            sx={{ flex: 1, minInlineSize: 0, justifyContent: "flex-start", textAlign: "start", gap: 1.25, px: 1, py: 1, borderRadius: "var(--k-shape-borderRadius)" }}
          >
            <Icon name={entry.file ? iconOf(entry.media_type) : shown ? "folder_open" : "folder"} size="small" sx={{ color: entry.file ? "text.secondary" : "primary.main" }} />
            <Typography component="span" sx={{ flex: 1, minInlineSize: 0, overflowWrap: "anywhere", fontWeight: entry.file ? 400 : 600 }}>
              {name}
            </Typography>
            {typeof entry.size === "number" ? (
              <Typography component="span" variant="caption" color="text.secondary" sx={{ flex: "none" }}>
                {sizeText(entry.size, language)}
              </Typography>
            ) : (
              <Icon name={shown ? "keyboard_arrow_up" : "keyboard_arrow_down"} size="small" sx={{ color: "text.secondary" }} />
            )}
          </ButtonBase>
          {manages ? (
            <ItemMenu
              label={t("activity_folder.actions.of", { name })}
              disabled={busy || refreshing}
              actions={[
                !entry.file && { label: t("activity_folder.add"), icon: "upload_file", onSelect: () => setDoing({ what: "add", folder: entry.path }) },
                !entry.file && { label: t("activity_folder.create"), icon: "create_new_folder", onSelect: () => setDoing({ what: "create", folder: entry.path }) },
                { label: t("activity_folder.rename"), icon: "edit", onSelect: () => setDoing({ what: "rename", entry }) },
                placesFor(entries, entry).length > 0 && { label: t("activity_folder.move"), icon: "drive_file_move", onSelect: () => setDoing({ what: "move", entry }) },
                { label: t("activity_folder.delete"), icon: "delete", danger: true, onSelect: () => setDoing({ what: "delete", entry }) },
              ]}
            />
          ) : null}
        </Stack>
        {!entry.file && shown ? inside.length ? level(inside) : <Typography variant="body2" color="text.secondary" sx={{ paddingInlineStart: 6.5, py: 0.5 }}>{t("activity_folder.empty.folder")}</Typography> : null}
      </Box>
    );
  };
  const level = (branches: readonly Branch[], first = false) => (
    <Box component="ul" aria-label={first ? t("activity_folder.files") : undefined} sx={{ listStyle: "none", m: 0, p: 0, ...(first ? {} : { marginInlineStart: 3 }) }}>
      {branches.map(row)}
    </Box>
  );
  const removed = doing?.what === "delete" ? doing.entry : null;
  const insideRemoved = removed && !removed.file ? entries.filter((one) => one.file && one.path.startsWith(`${removed.path}/`)).length : 0;

  return (
    <Card component="section" aria-label={t("activity_folder.files")}>
      <CardContent sx={{ p: { xs: 2, md: 3 }, "&:last-child": { pb: { xs: 2, md: 3 } } }}>
        <Stack spacing={1.5}>
          <Stack direction="row" sx={{ alignItems: "center", flexWrap: "wrap", gap: 1 }}>
            <Typography variant="body2" color="text.secondary" sx={{ flex: "1 1 10rem" }}>
              {files ? t("activity_folder.count", { n: files, size: sizeText(folder.size, language) }) : null}
            </Typography>
            {manages ? (
              <>
                <Button variant="tonal" icon="upload_file" onClick={() => setDoing({ what: "add", folder: "" })}>
                  {t("activity_folder.add")}
                </Button>
                <Button variant="outlined" icon="create_new_folder" onClick={() => setDoing({ what: "create", folder: "" })}>
                  {t("activity_folder.create")}
                </Button>
              </>
            ) : null}
            {folder.archive === "offered" ? (
              <Button variant={manages ? "outlined" : "tonal"} icon="download" href={`/api/v1${base}/archive`}>
                {t("activity_folder.archive")}
              </Button>
            ) : null}
          </Stack>
          {folder.archive === "too_large" ? (
            <Typography variant="body2" color="text.secondary">
              {t("activity_folder.archive.large")}
            </Typography>
          ) : null}
          {tree.length ? level(tree, true) : <EmptyState icon="folder" message={t("activity_folder.empty")} />}
        </Stack>
      </CardContent>
      <AddFiles
        open={doing?.what === "add"}
        entries={entries}
        folder={doing?.what === "add" ? doing.folder : ""}
        scope={scope}
        onAdded={(inside, file) => run(() => browserApi(`${base}/entries`, { method: "POST", body: { folder: inside, file } }))}
        onClose={close}
      />
      <NameDialog
        open={doing?.what === "create" || doing?.what === "rename"}
        title={doing?.what === "rename" ? t("activity_folder.rename.title", { name: nameOf(doing.entry.path) }) : t("activity_folder.create")}
        name={doing?.what === "rename" ? nameOf(doing.entry.path) : ""}
        submit={doing?.what === "rename" ? t("activity_folder.rename") : t("activity_folder.create.submit")}
        problem={problems["path"]}
        busy={busy}
        onChange={() => forget()}
        onName={(name) => void (doing?.what === "rename" ? change(doing.entry, within(folderOf(doing.entry.path), name)) : doing?.what === "create" ? create(doing.folder, name) : undefined)}
        onClose={close}
      />
      <PlaceDialog
        open={doing?.what === "move"}
        title={doing?.what === "move" ? t("activity_folder.move.title", { name: nameOf(doing.entry.path) }) : ""}
        places={doing?.what === "move" ? placesFor(entries, doing.entry) : []}
        busy={busy}
        onPlace={(place) => void (doing?.what === "move" ? change(doing.entry, within(place, nameOf(doing.entry.path))) : undefined)}
        onClose={close}
      />
      <ConfirmDialog
        open={removed !== null}
        title={t("activity_folder.delete.title", { name: removed ? nameOf(removed.path) : "" })}
        confirmLabel={t("activity_folder.delete")}
        cancelLabel={t("activity_folder.cancel")}
        busy={busy}
        onConfirm={() => void (removed && remove(removed))}
        onClose={close}
      >
        {insideRemoved ? t("activity_folder.delete.inside", { n: insideRemoved }) : t("activity_folder.delete.body")}
      </ConfirmDialog>
    </Card>
  );
}
