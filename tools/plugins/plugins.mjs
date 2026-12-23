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
 * Adds, updates and removes the plugins of other repositories. A plugin is brought to the folder of its type, at the
 * commit written in `plugins.toml`, so everything that builds Kampus finds it where it finds its own: the workspace of
 * Rust, that of npm, the texts and the icons. Then the registries, the lock files and the description of the API are
 * written again, so a plugin that does not compile with this build is told here and not when the images are built.
 *
 * Usage: node tools/plugins/plugins.mjs <command>
 *   add <git address> [--tag <tag> | --branch <branch> | --commit <commit>] [--path <folder in the repository>]
 *   update <package> [--tag <tag> | --branch <branch> | --commit <commit>]
 *   remove <package>
 *   fetch       bring every declared plugin again, at its commit
 *   list
 */
import fs from 'node:fs';
import path from 'node:path';
import { FILE, declare, declared, folderOf } from './registry.mjs';
import { DESCRIPTIONS, Refused, attempt, bring, run } from './source.mjs';

/** Whether a program is there. */
function has(program) {
  try {
    run(program, ['--version'], { shell: process.platform === 'win32' });
    return true;
  } catch {
    return false;
  }
}

const say = (line) => process.stdout.write(`${line}\n`);

/** Writes the registries of the server, and answers what the check of the repository says. */
const registries = (root) => run('node', ['tools/repo-check/check.mjs', '--fix'], { cwd: root });

/** Writes the registries of the server and the lock files for the plugins that are here now. */
function register(root) {
  try {
    say(registries(root));
  } catch (error) {
    throw new Refused(`the repository check refuses it:\n${String(error.stderr).trim()}`);
  }
  const locks = [['cargo', ['update', '--workspace', '--quiet']], ['npm', ['install', '--package-lock-only', '--ignore-scripts', '--no-audit', '--no-fund', '--silent']]];
  for (const [program, args] of locks) {
    if (!has(program)) {
      say(`Run ${program} ${args.join(' ')} to write its lock file: ${program} is not here.`);
      continue;
    }
    try {
      run(program, args, { cwd: root, shell: process.platform === 'win32' });
    } catch (error) {
      throw new Refused(`${program} cannot resolve what the plugin needs:\n${String(error.stderr).trim()}`);
    }
  }
  describe(root);
}

/** Compiles the server with the plugins that are here now, and writes what it says of itself. */
function describe(root) {
  if (!has('cargo')) return say('Run cargo test -p kampus-server with KAMPUS_UPDATE_OPENAPI=1 and KAMPUS_UPDATE_REFERENCE=1: cargo is not here.');
  say('Compiling the server with its plugins, to describe its API. The first time it takes some minutes.');
  try {
    for (const [command, file] of Object.entries(DESCRIPTIONS)) {
      const said = run('cargo', ['run', '--quiet', '--locked', '--package', 'kampus-server', '--', command], { cwd: root });
      fs.writeFileSync(path.join(root, file), `${said}\n`);
    }
  } catch (error) {
    throw new Refused(`the server does not compile with it:\n${String(error.stderr).trim()}`);
  }
}

/** The value of an option. */
function option(args, name) {
  const at = args.indexOf(`--${name}`);
  if (at === -1) return undefined;
  if (!args[at + 1] || args[at + 1].startsWith('--')) throw new Refused(`--${name} needs a value`);
  return args[at + 1];
}

/** The version the options ask for. */
function version(args) {
  const asked = Object.fromEntries(['tag', 'branch', 'commit'].map((name) => [name, option(args, name)]).filter(([, value]) => value));
  if (Object.keys(asked).length > 1) throw new Refused('say one of --tag, --branch and --commit');
  return asked;
}

/** The plugin a command names. */
function known(root, name) {
  const plugin = declared(root).find((one) => one.package === name);
  if (!plugin) throw new Refused(`${name ?? 'nothing'} is not in ${FILE}`);
  return plugin;
}

const COMMANDS = {
  add(root, [address, ...args]) {
    if (!address) throw new Refused('say the address of its repository');
    const plugin = bring(root, { git: address, path: option(args, 'path'), ...version(args) }, null);
    declare(root, [...declared(root).filter((one) => one.package !== plugin.package), plugin]);
    register(root);
    return `${plugin.package} is in ${folderOf(root, plugin.package)}, at ${plugin.commit}. Commit it with ${FILE}, the registries and the lock files, and build the images.`;
  },
  update(root, [name, ...args]) {
    const { git: address, path: at, tag, branch } = known(root, name);
    const asked = version(args);
    if (tag && !Object.keys(asked).length) throw new Refused(`${name} is at the tag ${tag}; say the new one with --tag`);
    const plugin = bring(root, { git: address, path: at, ...(Object.keys(asked).length ? asked : { branch }) }, name);
    declare(root, [...declared(root).filter((one) => one.package !== name), plugin]);
    register(root);
    return `${name} is at ${plugin.commit}.`;
  },
  remove(root, [name]) {
    known(root, name);
    fs.rmSync(path.join(root, folderOf(root, name)), { recursive: true, force: true });
    declare(root, declared(root).filter((one) => one.package !== name));
    register(root);
    return `${name} is out of the build. Its data stays until kampus-server uninstall ${name.replace(/^kampus-/, '').replace(/-/g, '_')} --yes, run with the new build.`;
  },
  fetch(root) {
    const plugins = declared(root);
    for (const plugin of plugins) bring(root, plugin, plugin.package);
    register(root);
    return `${plugins.length} plugin(s) brought.`;
  },
  list(root) {
    return declared(root).map((one) => `${one.package} ${one.tag ?? one.branch ?? ''} ${one.commit} ${one.git}`).join('\n') || `${FILE} declares no plugin.`;
  },
};

const [command, ...rest] = process.argv.slice(2);
try {
  if (!Object.hasOwn(COMMANDS, command ?? '')) throw new Refused(`say what to do: ${Object.keys(COMMANDS).join(', ')}`);
  const root = process.cwd();
  say(attempt(root, () => COMMANDS[command](root, rest), () => registries(root)));
} catch (error) {
  if (!(error instanceof Refused)) throw error;
  process.stderr.write(`plugins: ${error.message}\nNothing has changed.\n`);
  process.exitCode = 1;
}
