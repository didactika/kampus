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
// @package   tools/plugins
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/**
 * The plugins that come from repositories of their own, declared in `plugins.toml` at the root, and what the rest of
 * the tools asks about them: where each goes, which folders are not of this repository, and what a build needs so that
 * a crate that asks for Kampus by its address gets the crates of the build.
 */
import fs from 'node:fs';
import path from 'node:path';

/** The file that declares the plugins. */
export const FILE = 'plugins.toml';

/** The keys of a declared plugin, in the order they are written. */
const KEYS = ['package', 'git', 'path', 'tag', 'branch', 'commit'];

/** @typedef {{package: string, git: string, path?: string, tag?: string, branch?: string, commit: string}} Declared */

/**
 * The name and kind of a crate, from its manifest.
 *
 * @param {string} file Path of a `Cargo.toml`.
 * @returns {{name: string|null, version: string|null, kind: string|null}} What it says.
 */
export function describe(file) {
  const text = fs.readFileSync(file, 'utf8');
  return {
    name: text.match(/^name\s*=\s*"([^"]+)"/m)?.[1] ?? null,
    version: text.match(/^version\s*=\s*"([^"]+)"/m)?.[1] ?? null,
    kind: text.match(/\[package\.metadata\.kampus\][^[]*?kind\s*=\s*"([^"]+)"/s)?.[1] ?? null,
  };
}

/**
 * The plugins the file declares.
 *
 * @param {string} root Repository root.
 * @returns {Declared[]} The plugins, in the order of the file.
 */
export function declared(root) {
  const file = path.join(root, FILE);
  if (!fs.existsSync(file)) return [];
  return fs.readFileSync(file, 'utf8').split(/^\[\[plugin\]\]\s*$/m).slice(1).map((block) =>
    Object.fromEntries(KEYS.map((key) => [key, block.match(new RegExp(`^${key}\\s*=\\s*("(?:[^"\\\\\\n]|\\\\.)*")\\s*$`, 'm'))?.[1]])
      .filter(([, value]) => value).map(([key, value]) => [key, JSON.parse(value)])));
}

/**
 * Writes the plugins, sorted by package, after the comments of the file.
 *
 * @param {string} root Repository root.
 * @param {Declared[]} plugins The plugins.
 */
export function declare(root, plugins) {
  const file = path.join(root, FILE);
  const top = fs.readFileSync(file, 'utf8').split(/^\[\[plugin\]\]\s*$/m)[0].trimEnd();
  const blocks = [...plugins].sort((a, b) => a.package.localeCompare(b.package))
    .map((plugin) => ['[[plugin]]', ...KEYS.filter((key) => plugin[key]).map((key) => `${key} = ${JSON.stringify(plugin[key])}`)].join('\n'));
  fs.writeFileSync(file, `${[top, ...blocks].join('\n\n')}\n`);
}

/**
 * The types a plugin may be of: those with a crate of kind `type`, and the ports, whose plugins are adapters.
 *
 * @param {string} root Repository root.
 * @returns {{type: string, group: 'plugins'|'adapters'}[]} The types, the longest name first.
 */
export function types(root) {
  const crates = path.join(root, 'crates');
  if (!fs.existsSync(crates)) return [];
  return fs.readdirSync(crates)
    .filter((name) => fs.existsSync(path.join(crates, name, 'Cargo.toml')))
    .map((name) => ({ type: name, kind: describe(path.join(crates, name, 'Cargo.toml')).kind }))
    .filter(({ kind }) => kind === 'type' || kind === 'port')
    .map(({ type, kind }) => ({ type, group: kind === 'type' ? 'plugins' : 'adapters' }))
    .sort((a, b) => b.type.length - a.type.length || a.type.localeCompare(b.type));
}

/**
 * Where a plugin goes, from its package: `kampus-widget-agenda` in `crates/widget/plugins/agenda`.
 *
 * @param {string} root Repository root.
 * @param {string} name The package.
 * @returns {string|null} The folder relative to the root, or null when the name carries no type of this build.
 */
export function folderOf(root, name) {
  const found = types(root).find(({ type }) => name.startsWith(`kampus-${type}-`));
  if (!found || !/^kampus-[a-z][a-z0-9-]*[a-z0-9]$/.test(name)) return null;
  return `crates/${found.type}/${found.group}/${name.slice(`kampus-${found.type}-`.length).replace(/-/g, '_')}`;
}

/**
 * The folders that hold the plugin of another repository: the declared ones, and those that are a repository of their
 * own, as when somebody writes a plugin in its place. Their files keep the rules of their authors.
 *
 * @param {string} root Repository root.
 * @returns {Set<string>} Folders relative to the root, with forward slashes.
 */
export function externalFolders(root) {
  const found = new Set(declared(root).map((plugin) => folderOf(root, plugin.package)).filter(Boolean));
  for (const { type, group } of types(root)) {
    const dir = path.join(root, 'crates', type, group);
    if (!fs.existsSync(dir)) continue;
    for (const name of fs.readdirSync(dir)) if (fs.existsSync(path.join(dir, name, '.git'))) found.add(`crates/${type}/${group}/${name}`);
  }
  return found;
}

/**
 * The crates of this repository, by package.
 *
 * @param {string} root Repository root.
 * @returns {Map<string, string>} The folder of each, relative to the root.
 */
function ownCrates(root) {
  const crates = path.join(root, 'crates');
  return new Map(fs.readdirSync(crates).map((name) => [name, path.join(crates, name, 'Cargo.toml')])
    .filter(([, manifest]) => fs.existsSync(manifest))
    .map(([name, manifest]) => [describe(manifest).name, `crates/${name}`]));
}

/**
 * What the root manifest needs so that a plugin that asks for the crates of Kampus by the address of a repository, to
 * build on its own, gets those of this build: two copies of a crate are two sets of types, which do not fit.
 *
 * @param {string} root Repository root.
 * @returns {string} The `[patch]` tables, empty when no plugin needs them.
 */
export function patches(root) {
  const own = ownCrates(root);
  const wanted = new Map();
  for (const folder of externalFolders(root)) {
    const manifest = path.join(root, folder, 'Cargo.toml');
    if (!fs.existsSync(manifest)) continue;
    let table = null;
    for (const line of fs.readFileSync(manifest, 'utf8').split('\n')) {
      const section = line.match(/^\s*\[([^\]]+)\]/)?.[1];
      if (section) table = section.match(/dependencies\.(kampus-[a-z0-9-]+)$/)?.[1] ?? null;
      const name = table ?? line.match(/^\s*(kampus-[a-z0-9-]+)\s*=/)?.[1];
      const git = line.match(/\bgit\s*=\s*"([^"]+)"/)?.[1];
      if (!name || !git || !own.has(name)) continue;
      const url = git.replace(/\/+$/, '');
      if (!wanted.has(url)) wanted.set(url, new Set());
      wanted.get(url).add(name);
    }
  }
  return [...wanted].sort(([a], [b]) => a.localeCompare(b))
    .map(([url, names]) => [`[patch.${JSON.stringify(url)}]`, ...[...names].sort().map((name) => `${name} = { path = ${JSON.stringify(own.get(name))} }`)].join('\n'))
    .join('\n\n');
}

/**
 * Whether a version is in a Cargo requirement: comparators separated by commas, a bare version meaning `^`.
 *
 * @param {string} version A semantic version.
 * @param {string} requirement The requirement (`>=0.1.0, <0.3.0`).
 * @returns {boolean} True when every comparator holds.
 */
export function matches(version, requirement) {
  const parts = (text) => text.split('-')[0].split('.').map(Number);
  const compare = (a, b) => (a[0] - (b[0] ?? 0)) || ((a[1] ?? 0) - (b[1] ?? 0)) || ((a[2] ?? 0) - (b[2] ?? 0));
  const at = parts(version);
  return requirement.split(',').map((one) => one.trim()).filter(Boolean).every((one) => {
    if (one === '*') return true;
    const [, op, text] = one.match(/^(>=|<=|>|<|=|\^|~)?\s*(\d+(?:\.\d+){0,2}(?:-[\w.]+)?)$/) ?? [];
    if (!text) return false;
    const to = parts(text);
    if (op === '>=') return compare(at, to) >= 0;
    if (op === '<=') return compare(at, to) <= 0;
    if (op === '>') return compare(at, to) > 0;
    if (op === '<') return compare(at, to) < 0;
    if (op === '=') return to.every((n, i) => at[i] === n);
    const fixed = op === '~' ? Math.min(to.length, 2) : Math.max(1, Math.min(to.findIndex((n) => n > 0) + 1 || to.length, to.length));
    return compare(at, to) >= 0 && to.slice(0, fixed).every((n, i) => at[i] === n);
  });
}

/**
 * What is wrong with the declared plugins.
 *
 * @param {string} root Repository root.
 * @returns {string[]} The problems.
 */
export function problems(root) {
  const found = [];
  const seen = new Set();
  const release = fs.readFileSync(path.join(root, 'version.toml'), 'utf8').match(/^version\s*=\s*"([^"]+)"/m)?.[1] ?? '0.0.0';
  for (const plugin of declared(root)) {
    const name = plugin.package ?? '(no package)';
    const folder = plugin.package ? folderOf(root, plugin.package) : null;
    if (seen.has(name)) found.push(`${FILE}: ${name} is declared twice`);
    seen.add(name);
    if (!folder) {
      found.push(`${FILE}: ${name} is not kampus-<type>-<name>, with a type of this build: ${types(root).map((t) => t.type).sort().join(', ')}`);
      continue;
    }
    if (!plugin.git || !plugin.commit) found.push(`${FILE}: ${name} says no git address or no commit`);
    const manifest = path.join(root, folder, 'Cargo.toml');
    if (!fs.existsSync(manifest)) {
      found.push(`${folder}: ${name} is declared but is not here; bring it with tools/plugins (fetch)`);
      continue;
    }
    if (describe(manifest).name !== name) found.push(`${folder}/Cargo.toml: the package is ${describe(manifest).name}, and ${FILE} declares ${name}`);
    const versions = path.join(root, folder, 'version.toml');
    const range = fs.existsSync(versions) ? fs.readFileSync(versions, 'utf8').match(/^kampus\s*=\s*"([^"]+)"/m)?.[1] : null;
    if (range && !matches(release, range)) found.push(`${folder}: ${name} supports Kampus ${range}, not ${release}`);
  }
  return found;
}
