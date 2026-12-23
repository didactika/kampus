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
// @package   tools/repo-check
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
/**
 * What the server renders and what runs in the browser: a page or any other file of the server takes from a file marked
 * "use client" only its components and types. A constant or a function of such a file reaches the server as a reference
 * and fails when the page is asked for, which the types do not tell; it belongs in a file of its own that both read.
 */

import fs from 'node:fs';
import path from 'node:path';

const IMPORT = /^import\s+(?!type\b)\{([^}]*)\}\s+from\s+"(\.{1,2}\/[^"]+)";/gm;

/** Every source file under a directory, but the installed and the built. */
function walk(dir) {
  if (!fs.existsSync(dir)) return [];
  return fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    if (['node_modules', '.next', 'ui'].includes(e.name)) return [];
    return e.isDirectory() ? walk(path.join(dir, e.name)) : /\.tsx?$/.test(e.name) ? [path.join(dir, e.name)] : [];
  });
}

/** Whether a file runs in the browser. */
const runsInBrowser = (text) => /^"use client";/m.test(text);

/**
 * Checks the client.
 *
 * @param {string} root Repository root.
 * @returns {{problems: string[], summary: string}} Problems found and a one-line summary.
 */
export function checkBoundary(root) {
  const files = new Map(walk(path.join(root, 'web', 'src')).map((file) => [file, fs.readFileSync(file, 'utf8')]));
  const problems = [];
  let checked = 0;
  for (const [file, text] of files) {
    if (runsInBrowser(text)) continue;
    checked += 1;
    for (const [, names, from] of text.matchAll(IMPORT)) {
      const base = path.resolve(path.dirname(file), from);
      const target = [`${base}.tsx`, `${base}.ts`, path.join(base, 'index.ts')].find((f) => files.has(f));
      if (!target || !runsInBrowser(files.get(target))) continue;
      for (const name of names.split(',').map((n) => n.trim()).filter((n) => n && !n.startsWith('type '))) {
        const real = name.split(/\s+as\s+/)[0];
        if (/^[A-Z][A-Za-z0-9]*[a-z][A-Za-z0-9]*$/.test(real) || /^use[A-Z]/.test(real)) continue;
        const rel = (f) => path.relative(root, f).split(path.sep).join('/');
        problems.push(`${rel(file)}: takes ${real} from ${rel(target)}, which runs in the browser; it belongs in a file both read`);
      }
    }
  }
  return { problems, summary: `${checked} file(s) of the server take only components from the browser` };
}
