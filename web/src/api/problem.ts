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

/** What the API answers when it refuses a request, and how an answer is read. */

/** One failing field of a validation problem: the field and the rule it breaks. */
export interface ProblemField {
  readonly field: string;
  readonly rule: string;
}

/** The start of the digest of a failure of the API, the only thing of it a page rendered on the server gives the browser. */
const DIGEST = "api:";

/**
 * A problem the API answered with: its status, the code of its problem details, its values and failing fields. The
 * status is 0 when the API could not be reached.
 */
export class ApiError extends Error {
  /** What an error boundary of the browser reads of a failure of the server: its status and its code. */
  readonly digest: string;

  constructor(
    readonly status: number,
    readonly code: string,
    readonly params: Readonly<Record<string, string>> = {},
    readonly fields: readonly ProblemField[] = [],
  ) {
    super(code);
    this.name = "ApiError";
    this.digest = `${DIGEST}${status}:${code}`;
  }

  /** The rules a field breaks. */
  rulesOf(field: string): string[] {
    return this.fields.filter((f) => f.field === field).map((f) => f.rule);
  }
}

/** The status of the failure an error boundary was given, whether it happened in the browser or on the server; none for one that is not of the API. */
export function statusOf(failure: { readonly digest?: string }): number | null {
  const found = failure.digest?.startsWith(DIGEST) ? Number(failure.digest.split(":")[1]) : Number.NaN;
  return Number.isInteger(found) ? found : null;
}

/** The answers that say something is not there, or is not for this person: any other is a failure that may pass. */
const ABSENT = new Set([400, 401, 403, 404, 405, 409, 410, 413, 415, 422]);

/** Whether a failure says that what was asked for is of no use to the person, rather than that it could not be told. */
export function isAbsent(failure: unknown): boolean {
  return failure instanceof ApiError && ABSENT.has(failure.status);
}

/** The JSON of a text, or nothing for one that is not JSON, such as the page a proxy answers with. */
function parsed(text: string): unknown {
  try {
    return text ? JSON.parse(text) : undefined;
  } catch {
    return undefined;
  }
}

/** Reads an answer of the API: its JSON, or an `ApiError` with the code, values and fields of the problem. */
export async function answer<T>(response: Response): Promise<T> {
  if (response.status === 204) return undefined as T;
  const data = parsed(await response.text());
  if (!response.ok) {
    const problem = (typeof data === "object" && data !== null ? data : {}) as { code?: unknown; params?: unknown; fields?: unknown };
    const params = typeof problem.params === "object" && problem.params !== null ? (problem.params as Record<string, string>) : {};
    const fields = Array.isArray(problem.fields) ? (problem.fields as ProblemField[]) : [];
    throw new ApiError(response.status, problem.code === undefined ? "unknown" : String(problem.code), params, fields);
  }
  return data as T;
}

/** Asks and reads the answer; an API that cannot be reached is an `ApiError` of status 0. */
export async function asking<T>(ask: () => Promise<Response>): Promise<T> {
  let response: Response;
  try {
    response = await ask();
  } catch {
    throw new ApiError(0, "unreachable");
  }
  return answer<T>(response);
}
