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

/** Brings the files of a plugin from its repository to its folder, at a commit, and nothing that is not a file of it. */
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { FILE, declared, describe, folderOf, types } from './registry.mjs';

/** What stops a command, told without a trace. */
export class Refused extends Error {}

/** What the server says of its build, by the command that says it: the API the client takes its types from, and what
 *  every module declares. */
export const DESCRIPTIONS = { openapi: 'web/sdk/openapi.json', reference: 'docs/03-design/reference.json' };

/** What of a repository is not the plugin. */
const LEFT_OUT = new Set(['.git', 'target', 'node_modules']);

/** Runs a program and returns what it prints. */
export function run(program, args, options = {}) {
  return execFileSync(program, args, { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024, stdio: ['ignore', 'pipe', 'pipe'], ...options }).trim();
}

/** Runs git, and tells what it said when it fails. */
function git(args) {
  try {
    return run('git', ['-c', 'advice.detachedHead=false', '-c', 'core.autocrlf=false', ...args]);
  } catch (error) {
    throw new Refused(`git ${args[0]} failed: ${String(error.stderr ?? error.message).trim()}`);
  }
}

/** The files of a plugin, refusing links, which could lead out of its folder. */
function copy(from, to) {
  fs.mkdirSync(to, { recursive: true });
  for (const entry of fs.readdirSync(from, { withFileTypes: true })) {
    if (LEFT_OUT.has(entry.name)) continue;
    const [source, target] = [path.join(from, entry.name), path.join(to, entry.name)];
    if (entry.isSymbolicLink()) throw new Refused(`${entry.name} is a symbolic link; a plugin holds only files`);
    if (entry.isDirectory()) copy(source, target);
    else fs.copyFileSync(source, target);
  }
}

/**
 * Brings a plugin from its repository to its folder.
 *
 * @param {string} root Repository root.
 * @param {{git: string, path?: string, tag?: string, branch?: string, commit?: string}} source Where it is.
 * @param {string|null} expected The package it must be, when it is known.
 * @returns {import('./registry.mjs').Declared} The plugin, with the commit brought.
 */
export function bring(root, source, expected) {
  if (source.git.startsWith('-')) throw new Refused(`${source.git} is not the address of a repository`);
  if (/^\w+:\/\/[^/@]*:[^/@]*@/.test(source.git)) throw new Refused(`the address carries a password, which ${FILE} would publish; give git its credentials another way`);
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'kampus-plugin-'));
  const staged = fs.mkdtempSync(path.join(os.tmpdir(), 'kampus-plugin-'));
  try {
    const wanted = source.commit ? [] : source.tag ?? source.branch ? ['--depth', '1', '--branch', source.tag ?? source.branch] : ['--depth', '1'];
    git(['clone', '--quiet', ...wanted, '--', source.git, work]);
    if (source.commit) git(['-C', work, 'checkout', '--quiet', '--detach', `${source.commit}^{commit}`]);
    const commit = git(['-C', work, 'rev-parse', 'HEAD']);
    const inside = path.resolve(work, source.path ?? '.');
    if (inside !== path.resolve(work) && !inside.startsWith(path.resolve(work) + path.sep)) throw new Refused('--path leads out of the repository');
    const manifest = path.join(inside, 'Cargo.toml');
    if (!fs.existsSync(manifest)) throw new Refused(`${source.git} has no Cargo.toml ${source.path ? `in ${source.path}` : 'at its root; say where the plugin is with --path'}`);
    if (/^\[workspace/m.test(fs.readFileSync(manifest, 'utf8'))) throw new Refused('its Cargo.toml has a [workspace] of its own, and a plugin is a member of that of Kampus; keep it in another folder and say where the plugin is with --path');
    const { name, kind } = describe(manifest);
    if (expected && name !== expected) throw new Refused(`${source.git} holds ${name}, not ${expected}`);
    const folder = name && folderOf(root, name);
    if (!folder) throw new Refused(`${name} is not kampus-<type>-<name>; the types of this build are ${types(root).map((t) => t.type).sort().join(', ')}`);
    const group = folder.split('/')[2];
    if (kind !== (group === 'adapters' ? 'adapter' : 'module')) throw new Refused(`${name}: [package.metadata.kampus] kind must be "${group === 'adapters' ? 'adapter' : 'module'}"`);
    const target = path.join(root, folder);
    if (fs.existsSync(target) && !declared(root).some((plugin) => plugin.package === name)) throw new Refused(`${folder} exists and is not of ${FILE}; remove it first`);
    if (fs.existsSync(path.join(target, '.git'))) throw new Refused(`${folder} is a repository somebody works in; it stays as it is`);
    copy(inside, staged);
    fs.rmSync(target, { recursive: true, force: true });
    fs.cpSync(staged, target, { recursive: true });
    const { git: address, path: at, tag, branch } = source;
    return { package: name, git: address, path: at, tag, branch, commit };
  } finally {
    for (const folder of [work, staged]) fs.rmSync(folder, { recursive: true, force: true });
  }
}

/** What a change of the plugins writes besides their folders and what is written from them. */
const FILES = [FILE, 'Cargo.lock', 'package-lock.json', ...Object.values(DESCRIPTIONS)];

/**
 * Makes a change of the plugins whole or not at all: when it fails, their folders, their file and the lock files are
 * again what they were.
 *
 * @template T
 * @param {string} root Repository root.
 * @param {() => T} change The change.
 * @param {() => void} settle Writes again what is written from the folders.
 * @returns {T} What the change answers.
 */
export function attempt(root, change, settle) {
  const kept = fs.mkdtempSync(path.join(os.tmpdir(), 'kampus-plugins-'));
  const folders = () => declared(root).map((plugin) => folderOf(root, plugin.package)).filter((folder) => folder && !fs.existsSync(path.join(root, folder, '.git')));
  const before = folders();
  const move = (from, to, names) => {
    for (const name of names) if (fs.existsSync(path.join(from, name))) fs.cpSync(path.join(from, name), path.join(to, name), { recursive: true });
  };
  try {
    move(root, kept, [...before, ...FILES]);
    return change();
  } catch (error) {
    for (const folder of new Set([...before, ...folders()])) fs.rmSync(path.join(root, folder), { recursive: true, force: true });
    move(kept, root, [...before, ...FILES]);
    try {
      settle();
    } catch (unsettled) {
      throw new Error(`${error.message}\nThe registries could not be written again either (run the repository check with --fix): ${unsettled.message}`, { cause: error });
    }
    throw error;
  } finally {
    fs.rmSync(kept, { recursive: true, force: true });
  }
}
