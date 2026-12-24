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
 * What the page of a course brings to whoever reads it, followed from its sources: neither the view of a type of
 * activity nor what writes content, which come by `import()` where they show. A type added to the build then adds
 * nothing to the page of every course.
 */

import { dirname, posix } from "node:path";

import ts from "typescript";
import { describe, expect, it } from "vitest";

import { sources, textOf } from "./sources";

const PAGES = "web/src/app";

/** What the client offers to plugins: only the parts named by whoever imports them are loaded. */
const OFFERED: Readonly<Record<string, string>> = { "@kampus/web/host": "web/src/host/index.ts", "@kampus/web/host/client": "web/src/host/client.ts" };

/** A module imported when the one that names it is, and the names it takes; none stands for all. */
interface Import {
  readonly from: string;
  readonly names?: readonly string[];
}

const every = new Set([...sources("web/src"), ...sources("crates"), ...["activities", "outlines", "widgets"].map((kind) => `web/src/plugins/${kind}.generated.ts`)]);

/** The source an address names from a file; none when it is a package of others or not a source. */
function resolved(address: string, file: string): string | undefined {
  if (OFFERED[address]) return OFFERED[address];
  const plugin = /^@kampus\/([a-z]+)-([a-z0-9-]+)$/.exec(address);
  const place = plugin ? `crates/${plugin[1]}/plugins/${plugin[2]?.replace(/-/g, "_")}/web/src` : address.startsWith(".") ? posix.join(dirname(file), address) : undefined;
  return place && [place, `${place}.ts`, `${place}.tsx`, `${place}/index.ts`].find((one) => every.has(one));
}

/** What a source loads with itself: its imports and what it exports from others, without types nor `import()`. */
function importsOf(file: string, wanted?: ReadonlySet<string>): Import[] {
  const tree = ts.createSourceFile(file, textOf(file), ts.ScriptTarget.Latest, false, file.endsWith("x") ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  return tree.statements.flatMap((one): Import[] => {
    if (ts.isImportDeclaration(one) && ts.isStringLiteral(one.moduleSpecifier)) {
      if (one.importClause?.isTypeOnly) return [];
      const named = one.importClause?.namedBindings;
      const names = named && ts.isNamedImports(named) ? named.elements.filter((e) => !e.isTypeOnly).map((e) => (e.propertyName ?? e.name).text) : undefined;
      return names?.length === 0 && !one.importClause?.name ? [] : [{ from: one.moduleSpecifier.text, names }];
    }
    if (ts.isExportDeclaration(one) && one.moduleSpecifier && ts.isStringLiteral(one.moduleSpecifier) && !one.isTypeOnly) {
      const named = one.exportClause && ts.isNamedExports(one.exportClause) ? one.exportClause.elements.filter((e) => !e.isTypeOnly && (!wanted || wanted.has(e.name.text))) : undefined;
      return named?.length === 0 ? [] : [{ from: one.moduleSpecifier.text, names: named?.map((e) => (e.propertyName ?? e.name).text) }];
    }
    return [];
  });
}

/** Every source loaded with some others. */
function loadedWith(first: readonly string[]): Set<string> {
  const seen = new Set<string>();
  const waiting: { readonly file: string; readonly wanted?: ReadonlySet<string> }[] = first.map((file) => ({ file }));
  for (let next = waiting.pop(); next; next = waiting.pop()) {
    const { file, wanted } = next;
    const offered = Object.values(OFFERED).includes(file);
    if (!offered && seen.has(file)) continue;
    seen.add(file);
    for (const { from, names } of importsOf(file, offered ? wanted : undefined)) {
      const to = resolved(from, file);
      if (to) waiting.push({ file: to, wanted: names && new Set(names) });
    }
  }
  return seen;
}

/** The address of a page or a layout, without the groups of routes. */
const addressOf = (file: string) => `/${dirname(file).slice(PAGES.length + 1).split("/").filter((part) => part && !/^\(.*\)$/.test(part)).join("/")}`;

const pages = sources(PAGES);
const page = pages.filter((file) => file.endsWith("/page.tsx") && addressOf(file) === "/courses/[id]");
const layouts = pages.filter((file) => file.endsWith("/layout.tsx") && page.some((one) => one.startsWith(`${dirname(file)}/`)));
const loaded = [...loadedWith([...page, ...layouts])];

describe("the page of a course", () => {
  it("is found with what it shows", () => {
    expect(page).toHaveLength(1);
    expect(loaded).toContain("web/src/features/course/CourseOutline.tsx");
    expect(loaded).toContain("web/src/features/layouts/ArrangedPage.tsx");
  });

  it("loads no type of activity", () => {
    expect(loaded.filter((file) => file.startsWith("crates/activity/") || file === "web/src/plugins/activities.generated.ts" || file.startsWith("web/src/features/course/activity/materials"))).toEqual([]);
  });

  it("loads nothing that writes content or settings", () => {
    const writing = /\/(RichTextEditor|ContentEditor|EditingText|content-tools|ContentMedia|LanguagePicker|SettingControl|RowsControl|TypeSettings|ModuleDialog|WidgetSettings)\.tsx?$/;
    // The editor of the course has the name of the one of texts, and only asks for the rest when it opens.
    expect(loaded.filter((file) => writing.test(file) && !file.endsWith("/builder/ContentEditor.tsx"))).toEqual([]);
  });
});
