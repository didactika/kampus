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

/** React needs the hooks of a component called always and in the same order: one called only at times breaks the page when that changes. */

import ts from "typescript";
import { describe, expect, it } from "vitest";

import { sources, textOf } from "./sources";

/** The operators whose right side is reached only at times. */
const SHORT = new Set([ts.SyntaxKind.AmpersandAmpersandToken, ts.SyntaxKind.BarBarToken, ts.SyntaxKind.QuestionQuestionToken]);

/** Whether a statement may return from its function. */
function returns(statement: ts.Node): boolean {
  if (ts.isReturnStatement(statement)) return true;
  return !ts.isFunctionLike(statement) && Boolean(ts.forEachChild(statement, (child) => returns(child) || undefined));
}

/** Whether `node` is reached only at times from `parent`. */
function sometimes(node: ts.Node, parent: ts.Node): boolean {
  if (ts.isConditionalExpression(parent)) return node !== parent.condition;
  if (ts.isBinaryExpression(parent)) return node === parent.right && SHORT.has(parent.operatorToken.kind);
  if (ts.isIfStatement(parent)) return node !== parent.expression;
  if (ts.isBlock(parent) && ts.isFunctionLike(parent.parent)) return parent.statements.slice(0, parent.statements.indexOf(node as ts.Statement)).some(returns);
  return ts.isIterationStatement(parent, false);
}

/** The name of a function, its own or that of the constant that holds it. */
function nameOf(node: ts.SignatureDeclaration): string {
  return node.name?.getText() ?? (ts.isVariableDeclaration(node.parent) ? node.parent.name.getText() : "");
}

/** The hooks a source calls only at times, or out of a component and of another hook. */
function misplaced(path: string, text: string): string[] {
  const source = ts.createSourceFile(path, text, ts.ScriptTarget.Latest, true);
  const found: string[] = [];
  const visit = (node: ts.Node): void => {
    if (ts.isCallExpression(node)) {
      const hook = node.expression.getText().split(".").pop()!;
      if (/^use[A-Z]/.test(hook)) {
        let inner: ts.Node = node;
        let wrong = false;
        while (inner.parent && !ts.isFunctionLike(inner.parent)) {
          wrong ||= sometimes(inner, inner.parent);
          inner = inner.parent;
        }
        const owner = inner.parent && ts.isFunctionLike(inner.parent) ? nameOf(inner.parent) : "Module";
        if (wrong || !/^(use[A-Z]|[A-Z])/.test(owner)) found.push(`${hook} in ${path}:${source.getLineAndCharacterOfPosition(node.getStart()).line + 1}`);
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(source);
  return found;
}

describe("hooks", () => {
  it.each([
    ["in a choice", "function View() { useRead(open ? useSettled(query) : null); }"],
    ["after a return", "function View() { if (closed) return null; useSettled(query); }"],
    ["in a condition", "function View() { if (open) { useSettled(query); } }"],
    ["in an event", "function View() { return () => useSettled(query); }"],
  ])("are found when called %s", (_, text) => {
    expect(misplaced("view.tsx", text)).toEqual(["useSettled in view.tsx:1"]);
  });

  it("are called always and in the same order by the whole client", () => {
    expect(["web/src", "web/ui/src", "crates"].flatMap(sources).flatMap((path) => misplaced(path, textOf(path)))).toEqual([]);
  }, 30_000);
});
