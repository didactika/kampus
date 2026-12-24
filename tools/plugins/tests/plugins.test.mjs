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

/** The plugins of other repositories: brought from real ones on disk to a small copy of Kampus. */
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { after, beforeEach, test } from 'node:test';
import { rustBody as adapterRegistry } from '../../repo-check/adapters.mjs';
import { rustBody as moduleRegistry } from '../../repo-check/modules.mjs';
import { declare, declared, externalFolders, folderOf, matches, patches, problems } from '../registry.mjs';
import { attempt, bring } from '../source.mjs';

const work = fs.mkdtempSync(path.join(os.tmpdir(), 'kampus-plugins-test-'));
after(() => fs.rmSync(work, { recursive: true, force: true }));

/** Writes files under a folder, by relative path. */
function write(folder, files) {
  for (const [file, text] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(path.join(folder, file)), { recursive: true });
    fs.writeFileSync(path.join(folder, file), text);
  }
}

/** Runs git in a folder. */
function git(folder, ...args) {
  return execFileSync('git', ['-C', folder, '-c', 'user.name=Ada', '-c', 'user.email=ada@example.org', '-c', 'commit.gpgsign=false', ...args], { encoding: 'utf8' }).trim();
}

/** The manifest of a crate. */
const crate = (name, kind, rest = '') => `[package]\nname = "${name}"\nversion = "1.0.0"\n\n[package.metadata.kampus]\nkind = "${kind}"\n${rest}`;

let root;
let repository;
let count = 0;

beforeEach(() => {
  count += 1;
  root = path.join(work, `kampus-${count}`);
  repository = path.join(work, `plugin-${count}`);
  write(root, {
    'version.toml': '[platform]\nversion = "0.1.0"\n',
    'plugins.toml': '# What this build takes from elsewhere.\n',
    'crates/module/Cargo.toml': crate('kampus-module', 'foundation'),
    'crates/widget/Cargo.toml': crate('kampus-widget', 'type'),
    'crates/storage/Cargo.toml': crate('kampus-storage', 'port'),
  });
  write(repository, {
    'Cargo.toml': crate('kampus-widget-agenda', 'module', '\n[dependencies]\nkampus-module = { git = "https://example.org/kampus.git/", tag = "v0.1.0" }\nserde = "1"\n'),
    'version.toml': '[component]\nkampus = ">=0.1.0, <0.2.0"\n',
    LICENSE: 'AGPL',
    'web/strings/en.json': '{}',
    'target/debug/agenda': 'built',
  });
  git(repository, 'init', '--quiet', '--initial-branch', 'main');
  git(repository, 'add', '--all', '--force');
  git(repository, 'commit', '--quiet', '--message', 'one');
  git(repository, 'tag', 'v1.0.0');
});

test('a plugin is brought to the folder of its type at the commit of its tag, without its history or what it built', () => {
  const commit = git(repository, 'rev-parse', 'HEAD');
  write(repository, { 'src/lib.rs': '//! Later.' });
  git(repository, 'add', '--all');
  git(repository, 'commit', '--quiet', '--message', 'two');
  const plugin = bring(root, { git: repository, tag: 'v1.0.0' }, null);
  assert.equal(plugin.package, 'kampus-widget-agenda');
  assert.equal(plugin.commit, commit);
  assert.deepEqual(fs.readdirSync(path.join(root, 'crates/widget/plugins/agenda')).sort(), ['Cargo.toml', 'LICENSE', 'version.toml', 'web']);
});

test('a declared plugin is brought again at its commit, whatever its branch says now', () => {
  const first = bring(root, { git: repository }, null);
  declare(root, [first]);
  assert.deepEqual(declared(root), [JSON.parse(JSON.stringify(first))]);
  assert.match(fs.readFileSync(path.join(root, 'plugins.toml'), 'utf8'), /^# What this build takes from elsewhere\.\n/);
  write(repository, { 'src/lib.rs': '//! Later.' });
  git(repository, 'add', '--all');
  git(repository, 'commit', '--quiet', '--message', 'two');
  assert.equal(bring(root, first, first.package).commit, first.commit);
  assert.ok(!fs.existsSync(path.join(root, 'crates/widget/plugins/agenda/src')));
});

test('a plugin of a folder of its repository is brought alone, and one with another name is refused', () => {
  write(repository, { 'adapters/tape/Cargo.toml': crate('kampus-storage-tape', 'adapter'), 'other/Cargo.toml': crate('kampus-report-usage', 'module') });
  git(repository, 'add', '--all');
  git(repository, 'commit', '--quiet', '--message', 'two');
  assert.equal(bring(root, { git: repository, path: 'adapters/tape' }, null).package, 'kampus-storage-tape');
  assert.deepEqual(fs.readdirSync(path.join(root, 'crates/storage/adapters/tape')), ['Cargo.toml']);
  assert.throws(() => bring(root, { git: repository, path: 'other' }, null), /kampus-<type>-<name>; the types of this build are storage, widget/);
  assert.throws(() => bring(root, { git: repository, path: '../elsewhere' }, null), /out of the repository/);
  assert.throws(() => bring(root, { git: repository }, 'kampus-widget-clock'), /not kampus-widget-clock/);
  assert.throws(() => bring(root, { git: 'https://ada:secret@example.org/agenda.git' }, null), /carries a password/);
});

test('a change that fails leaves the plugins as they were', () => {
  declare(root, [bring(root, { git: repository, tag: 'v1.0.0' }, null)]);
  write(root, { 'Cargo.lock': 'one' });
  const before = fs.readFileSync(path.join(root, 'plugins.toml'), 'utf8');
  write(repository, { 'src/lib.rs': '//! Later.', 'adapters/tape/Cargo.toml': crate('kampus-storage-tape', 'adapter') });
  git(repository, 'add', '--all');
  git(repository, 'commit', '--quiet', '--message', 'two');
  let settled = 0;
  const change = () => {
    declare(root, [bring(root, { git: repository }, null), bring(root, { git: repository, path: 'adapters/tape' }, null)]);
    write(root, { 'Cargo.lock': 'two' });
    throw new Error('it cannot be resolved');
  };
  assert.throws(() => attempt(root, change, () => (settled += 1)), /cannot be resolved/);
  assert.equal(settled, 1);
  assert.equal(fs.readFileSync(path.join(root, 'plugins.toml'), 'utf8'), before);
  assert.equal(fs.readFileSync(path.join(root, 'Cargo.lock'), 'utf8'), 'one');
  assert.ok(!fs.existsSync(path.join(root, 'crates/widget/plugins/agenda/src')));
  assert.ok(!fs.existsSync(path.join(root, 'crates/storage/adapters/tape')));
});

test('a plugin with a workspace of its own is refused, since it is a member of that of Kampus', () => {
  write(repository, { 'Cargo.toml': `${crate('kampus-widget-agenda', 'module')}\n[workspace]\n` });
  git(repository, 'commit', '--all', '--quiet', '--message', 'two');
  assert.throws(() => bring(root, { git: repository }, null), /\[workspace\] of its own/);
});

test('a plugin never takes the folder of one of this repository or of a clone somebody works in', () => {
  write(root, { 'crates/widget/plugins/agenda/Cargo.toml': crate('kampus-widget-agenda', 'module') });
  assert.throws(() => bring(root, { git: repository }, null), /is not of plugins\.toml/);
  fs.mkdirSync(path.join(root, 'crates/widget/plugins/agenda/.git'));
  declare(root, [{ package: 'kampus-widget-agenda', git: repository, commit: 'a' }]);
  assert.throws(() => bring(root, { git: repository }, null), /somebody works in/);
});

test('the crates of Kampus a plugin asks for by address are those of the build', () => {
  assert.equal(patches(root), '');
  declare(root, [bring(root, { git: repository }, null)]);
  assert.deepEqual([...externalFolders(root)], ['crates/widget/plugins/agenda']);
  assert.equal(patches(root), '[patch."https://example.org/kampus.git"]\nkampus-module = { path = "crates/module" }');
});

test('a declared plugin that is missing, or for another release, is told', () => {
  declare(root, [{ package: 'kampus-widget-agenda', git: repository, commit: 'a' }]);
  assert.match(problems(root).join('\n'), /declared but is not here/);
  declare(root, [bring(root, { git: repository }, null)]);
  assert.deepEqual(problems(root), []);
  write(root, { 'version.toml': '[platform]\nversion = "0.2.0"\n' });
  assert.match(problems(root).join('\n'), /supports Kampus >=0\.1\.0, <0\.2\.0, not 0\.2\.0/);
});

test('the folder of a plugin comes from its package', () => {
  assert.equal(folderOf(root, 'kampus-widget-course-notes'), 'crates/widget/plugins/course_notes');
  assert.equal(folderOf(root, 'kampus-storage-tape'), 'crates/storage/adapters/tape');
  assert.equal(folderOf(root, 'kampus-attendance'), null);
  assert.equal(folderOf(root, 'kampus-widget-../../x'), null);
});

test('a requirement of versions is read as Cargo reads it', () => {
  for (const [version, requirement, fits] of [
    ['0.1.4', '0.1', true],
    ['0.2.0', '0.1', false],
    ['1.4.0', '1.2', true],
    ['2.0.0', '^1.2', false],
    ['1.2.9', '~1.2.3', true],
    ['1.3.0', '~1.2.3', false],
    ['1.0.0', '>=0.9, <1.0.0', false],
    ['1.0.0', '*', true],
  ]) assert.equal(matches(version, requirement), fits, `${version} in ${requirement}`);
});

test('a build with many plugins of others keeps its registries in the format the linter asks for', () => {
  const many = ['agenda', 'bookmarks', 'countdown', 'dictionary', 'exhibition'].map((name) => ({ crate: `kampus-widget-${name}`, port: 'mail', external: true }));
  for (const registry of [moduleRegistry(many, []), adapterRegistry(many)]) {
    assert.match(registry, /pub const EXTERNAL: &\[&str\] = &\[\n {4}"kampus-widget-agenda",\n/);
    assert.ok(registry.split('\n').every((line) => line.length <= 110 || line.startsWith('//')));
  }
});
