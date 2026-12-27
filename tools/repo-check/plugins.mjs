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
 * The plugins of the build keep to their contract: each plugin of a type lives in crates/<type>/plugins/<name> with the
 * folders its type asks for, names itself and its settings in its own texts, and its web part imports only what a
 * plugin may use, so removing a plugin is removing its folder and nothing inside the client depends on it.
 */

import fs from 'node:fs';
import path from 'node:path';

/** What the web part of a plugin may import: itself, React, the design system, the API types and the host API. */
const ALLOWED = [/^\.\.?\//, /^react$/, /^react-dom$/, /^@mui\/material(\/|$)/, /^next\/link$/, /^next\/image$/, /^next\/dynamic$/, /^@kampus\/ui$/, /^@kampus\/sdk$/, /^@kampus\/web\/host(\/(client|lists))?$/];

/** What a plugin may not bring as a dependency of its own: two copies of these on one page do not know each other. */
const SHARED = /^(react|react-dom|next|@mui\/.*|@emotion\/.*|@kampus\/.*)$/;

/**
 * The plugin types, by what the client asks of their plugins: whether they have a web package, where each declares what
 * it offers, and the texts it is told to people with.
 */
const TYPES = {
  widget: { package: true, file: 'src/settings/customise.rs', declares: /pub const WIDGETS: &\[WidgetDeclaration\]/, what: 'the widget in WIDGETS', texts: ['name', 'about'] },
  outline: { package: true, file: 'src/settings/courses.rs', declares: /pub const OUTLINES: &\[OutlineDeclaration\]/, what: 'the outline in OUTLINES', texts: ['name', 'about'] },
  activity: { package: true, file: 'src/settings/activities.rs', declares: /pub const ACTIVITY_TYPES: &\[ActivityTypeDeclaration\]/, what: 'the type of activity in ACTIVITY_TYPES', texts: ['name', 'about'] },
  question: { package: false, file: 'src/settings/questions.rs', declares: /pub const QUESTION_TYPES: &\[QuestionTypeDeclaration\]/, what: 'the type of question in QUESTION_TYPES', texts: ['name', 'about'] },
  local: { package: false, texts: ['name'] },
};

/** Every file under a directory. */
function walk(dir) {
  return fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(path.join(dir, e.name)) : [path.join(dir, e.name)]));
}

/**
 * The keys of the settings a plugin declares: those of a scope carry its name, those of what it offers do not, and those
 * of the rows of a list come after the key of the list.
 */
function settingsOf(plugin, code) {
  const folder = path.join(plugin, 'src', 'settings');
  if (!fs.existsSync(folder)) return [];
  return walk(folder).filter((f) => f.endsWith('.rs'))
    .flatMap((file) => {
      const source = fs.readFileSync(file, 'utf8');
      const above = [];
      return [...source.matchAll(/^( *)(?:.*\b)?(?:SettingDeclaration|WidgetSetting|ActivitySetting) \{(?:(?!Setting(?:Declaration)? \{)[\s\S])*?\bkey: (?:"([a-z0-9_.]+)"|([A-Z_]+))/gm)].flatMap(([, { length: depth }, written, constant]) => {
        const key = written ?? new RegExp(`const ${constant}: &str = "([a-z0-9_.]+)"`).exec(source)?.[1];
        while (above.length && above.at(-1).depth >= depth) above.pop();
        above.push({ depth, key });
        return key ? [above.map((one) => one.key).join('.')] : [];
      });
    })
    .map((key) => `setting.${key.startsWith(`${code}.`) ? key.slice(code.length + 1) : key}`);
}

/** Whether a file next to another works in the browser and comes with the page, not once it is shown. */
function comesAtOnce(folder, source) {
  const file = ['.tsx', '.ts'].map((ending) => path.join(folder, `${source}${ending}`)).find((one) => fs.existsSync(one));
  const text = file ? fs.readFileSync(file, 'utf8') : '';
  return /^\s*["']use client["'];/m.test(text) && !/from ["']next\/dynamic["']/.test(text);
}

/** The packages of its own the web part of a plugin brings, and what is wrong with them. */
function broughtBy(manifest, where) {
  const { dependencies = {} } = JSON.parse(fs.readFileSync(manifest, 'utf8'));
  const names = Object.keys(dependencies);
  return {
    names: names.filter((name) => !SHARED.test(name)),
    problems: names.filter((name) => SHARED.test(name)).map((name) => `${where}/web/package.json: ${name} is the one of the client; ask for it in peerDependencies`),
  };
}

/**
 * Checks the plugins of the build.
 *
 * @param {string} root Repository root.
 * @returns {{problems: string[], summary: string}} Problems found and a one-line summary.
 */
export function checkPlugins(root) {
  const problems = [];
  let count = 0;
  const crates = path.join(root, 'crates');
  for (const type of fs.readdirSync(crates)) {
    const folder = path.join(crates, type, 'plugins');
    const kind = TYPES[type];
    if (!kind || !fs.existsSync(folder)) continue;
    const needed = [...(kind.package ? ['package.json', 'src/index.ts'] : []), 'strings/en.json'];
    for (const name of fs.readdirSync(folder)) {
      count += 1;
      const plugin = path.join(folder, name);
      const where = path.relative(root, plugin).split(path.sep).join('/');
      const code = `${type}_${name}`;
      for (const file of needed) {
        if (!fs.existsSync(path.join(plugin, 'web', file))) problems.push(`${where}/web/${file}: a ${type} plugin needs it`);
      }
      const expected = `@kampus/${type}-${name.replace(/_/g, '-')}`;
      const manifest = path.join(plugin, 'web', 'package.json');
      let brought = [];
      if (fs.existsSync(manifest)) {
        if (JSON.parse(fs.readFileSync(manifest, 'utf8')).name !== expected) problems.push(`${where}/web/package.json: the package of this plugin is ${expected}`);
        const own = broughtBy(manifest, where);
        brought = own.names;
        problems.push(...own.problems);
      }
      if (kind.file) {
        const declaration = path.join(plugin, kind.file);
        if (!fs.existsSync(declaration) || !kind.declares.test(fs.readFileSync(declaration, 'utf8'))) problems.push(`${where}/${kind.file}: declares ${kind.what}`);
      }
      const english = path.join(plugin, 'web', 'strings', 'en.json');
      if (fs.existsSync(english)) {
        const texts = JSON.parse(fs.readFileSync(english, 'utf8'));
        for (const key of [...kind.texts, ...settingsOf(plugin, code)]) {
          if (!(`${code}.${key}` in texts)) problems.push(`${where}/web/strings/en.json: lacks ${code}.${key}`);
        }
      }
      const src = path.join(plugin, 'web', 'src');
      if (!fs.existsSync(src)) continue;
      for (const file of walk(src).filter((f) => /\.tsx?$/.test(f))) {
        const text = fs.readFileSync(file, 'utf8');
        const rel = path.relative(root, file).split(path.sep).join('/');
        const client = /^\s*["']use client["'];/m.test(text);
        const imports = [...text.matchAll(/^\s*(?:import|export)[^'"]*?from\s+["']([^"']+)["']/gm), ...text.matchAll(/\bimport\s*\(?\s*["']([^"']+)["']/g)];
        for (const [statement, source] of imports) {
          if (!ALLOWED.some((rule) => rule.test(source)) && !brought.some((name) => source === name || source.startsWith(`${name}/`))) {
            problems.push(`${rel}: a plugin imports ${source}; it may use only @kampus/ui, @kampus/sdk, @kampus/web/host, its client and lists, and what it lists in the dependencies of its package`);
          }
          // The pages of every type of activity know each of them, so what works in the browser would come with all of them.
          if (type === 'activity' && !client && /^\.\//.test(source) && !/^\s*import type /.test(statement) && comesAtOnce(path.dirname(file), source)) problems.push(`${rel}: ${source} works in the browser; bring it with next/dynamic, so that it comes only to the page that shows it`);
          // A type is erased when it compiles, so a client component may read the types of the server host.
          if (client && source === '@kampus/web/host' && !/^\s*import type /.test(statement)) problems.push(`${rel}: a client component imports @kampus/web/host/client, never the server host`);
        }
      }
    }
  }
  return { problems, summary: `${count} plugin(s) keep to their contract` };
}
