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
 * Sending a file to the API from the browser: an upload is opened into an area of a scope, its content is sent with
 * its progress, and it is completed into a file. An upload stays open for a while, so content that could not arrive is
 * sent again into the same upload.
 */

import { browserApi } from "../../api/browser";
import type { Words } from "../../api/explain";
import { ApiError, answer } from "../../api/problem";
import type { Translate } from "../../i18n/translator";

/** A file as the API answers it. */
export interface FileView {
  readonly id: string;
  readonly name: string;
  readonly media_type: string;
  readonly size: number;
  readonly area: string;
  readonly scope: string;
  readonly attached: boolean;
  readonly created_at: string;
}

/** Where a file goes. */
export interface Destination {
  /** The area, such as `users.picture`. */
  readonly area: string;
  /** The scope it is for. */
  readonly scope: string;
}

/** An upload being sent: what it sends, and how to stop it. */
export interface Sending {
  readonly done: Promise<FileView>;
  readonly abort: () => void;
}

/** Sends the content of an open upload, telling its progress from 0 to 1. */
function send(upload: string, file: Blob, onProgress: (share: number) => void, signal: { aborted: boolean; xhr?: XMLHttpRequest }): Promise<void> {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest();
    signal.xhr = xhr;
    xhr.open("PUT", `/api/v1/files/uploads/${upload}`);
    xhr.withCredentials = true;
    xhr.setRequestHeader("X-Kampus", "1");
    xhr.setRequestHeader("Accept", "application/json");
    xhr.setRequestHeader("Content-Type", "application/octet-stream");
    xhr.upload.onprogress = (event) => event.lengthComputable && onProgress(event.loaded / event.total);
    xhr.onerror = () => reject(new ApiError(0, "files.network"));
    xhr.onabort = () => reject(new ApiError(0, "files.aborted"));
    xhr.onload = () => {
      if (xhr.status >= 200 && xhr.status < 300) {
        onProgress(1);
        resolve();
        return;
      }
      answer(new Response(xhr.responseText, { status: xhr.status, headers: { "Content-Type": "application/json" } })).then(() => resolve(), reject);
    };
    xhr.send(file);
  });
}

/**
 * `uploadFile(file, { area, scope }, setShare)`: sends a file and answers it once complete. Content that could not
 * arrive is sent again, up to twice, into the same upload; a refusal of the API (too large, a type not allowed, a full
 * quota) is not.
 */
export function uploadFile(file: File | Blob, destination: Destination, onProgress: (share: number) => void, name = file instanceof File ? file.name : "file"): Sending {
  const signal: { aborted: boolean; xhr?: XMLHttpRequest } = { aborted: false };
  const done = (async () => {
    const stopped = () => {
      if (signal.aborted) throw new ApiError(0, "files.aborted");
    };
    const upload = await browserApi<{ readonly id: string }>("/files/uploads", {
      method: "POST",
      body: { area: destination.area, scope: destination.scope, name, media_type: file.type || null, size: file.size },
    });
    stopped();
    for (let attempt = 0; ; attempt += 1) {
      try {
        await send(upload.id, file, onProgress, signal);
        break;
      } catch (error) {
        if (signal.aborted || !(error instanceof ApiError) || error.status !== 0 || attempt >= 2) throw error;
      }
    }
    stopped();
    return browserApi<FileView>(`/files/uploads/${upload.id}`, { method: "POST" });
  })();
  return {
    done,
    abort: () => {
      signal.aborted = true;
      signal.xhr?.abort();
    },
  };
}

/**
 * `uploadWords(t, language, failure)`: the words for a file that could not be sent, to tell with `explain`; the
 * failure says the largest size its area takes.
 */
export function uploadWords(t: Translate, language: string, failure?: unknown): Words {
  const most = failure instanceof ApiError ? Number(failure.params["max_size"] ?? 0) : 0;
  return {
    "files.too_large": t("files.too_large", { size: sizeText(most, language) }),
    "files.type_not_allowed": t("files.type_not_allowed"),
    "files.quota_exceeded": t("files.quota_exceeded"),
    "files.network": t("files.network"),
  };
}

/** The size of a file in the units a person reads, such as "2.4 MB". */
export function sizeText(bytes: number, language: string): string {
  const units = ["byte", "kilobyte", "megabyte", "gigabyte"] as const;
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  // Bytes read as B in every language; the larger units are named by the language.
  if (unit === 0) return `${new Intl.NumberFormat(language).format(value)} B`;
  return new Intl.NumberFormat(language, { style: "unit", unit: units[unit], unitDisplay: "short", maximumFractionDigits: 1 }).format(value);
}
