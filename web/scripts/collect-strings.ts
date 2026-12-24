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
 * Writes the folder `src/i18n/generated`: every text of the client, one file per language, from one JSON file per
 * language in each place that has texts. The shell keeps its texts in `src/i18n/strings/<language>.json`; the UI module
 * of a Kampus module or a plugin keeps its own in `crates/<module>/web/strings/<language>.json`, under keys that start
 * with the name of its module. Adding a language is adding those files; adding a module adds its folder. The server
 * reads every language; the browser loads only the one of the page, in which a text the language lacks is already the
 * English one. Run with `npm run strings -w @kampus/web`; the build runs it first.
 */

import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import path from "node:path";

const web = path.resolve(import.meta.dirname, "..");
const repo = path.resolve(web, "..");

/** A folder of strings and the prefix every key of it must start with, if any. */
interface Source {
  readonly folder: string;
  readonly prefix: string | null;
}

const sources: Source[] = [{ folder: path.join(web, "src/i18n/strings"), prefix: null }];
const crates = path.join(repo, "crates");
for (const module of existsSync(crates) ? readdirSync(crates).sort() : []) {
  const folder = path.join(crates, module, "web/strings");
  if (existsSync(folder)) sources.push({ folder, prefix: `${module}.` });
  // The plugins of a type: crates/<type>/plugins/<name>/web/strings, under <type>_<name>.
  const plugins = path.join(crates, module, "plugins");
  for (const name of existsSync(plugins) ? readdirSync(plugins).sort() : []) {
    const strings = path.join(plugins, name, "web/strings");
    if (existsSync(strings)) sources.push({ folder: strings, prefix: `${module}_${name}.` });
  }
}

const bundles: Record<string, Record<string, string>> = {};
for (const { folder, prefix } of sources) {
  for (const file of readdirSync(folder).filter((f) => /^[a-z]{2,3}(-[A-Z]{2})?\.json$/.test(f)).sort()) {
    const language = file.replace(/\.json$/, "");
    const texts = JSON.parse(readFileSync(path.join(folder, file), "utf8")) as Record<string, unknown>;
    for (const [key, text] of Object.entries(texts)) {
      if (typeof text !== "string") throw new Error(`${folder}/${file}: ${key} is not a text`);
      if (prefix && !key.startsWith(prefix)) throw new Error(`${folder}/${file}: ${key} must start with ${prefix}`);
      const bundle = (bundles[language] ??= {});
      if (key in bundle) throw new Error(`${folder}/${file}: ${key} is defined twice`);
      bundle[key] = text;
    }
  }
}
if (!bundles["en"]) throw new Error("the shell has no English texts");

const header = readFileSync(path.join(web, "src/i18n/translator.ts"), "utf8").split("\n").slice(0, 33).join("\n");
const generated = path.join(web, "src/i18n/generated");
const written = "Written by `scripts/collect-strings.ts`; do not edit.";
const languages = Object.keys(bundles).sort((a, b) => (a === "en" ? -1 : b === "en" ? 1 : a.localeCompare(b)));
const english = bundles["en"];

/** The keys of the texts of the page shown when nothing else can be. */
const OUTAGE = ["error.unavailable", "error.unavailable.lead", "error.retry"];

/** The name a language takes in code, such as `ptBR` for `pt-BR`. */
const named = (language: string) => language.replace("-", "");

rmSync(generated, { recursive: true, force: true });
mkdirSync(generated, { recursive: true });
for (const language of languages) {
  const own = bundles[language] ?? {};
  const lines = Object.entries({ ...english, ...own })
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([key, text]) => `  ${JSON.stringify(key)}: ${JSON.stringify(text)},`);
  // The grammar of a language is its own: it lacks nothing of that of another.
  const missing = Object.keys(english).filter((key) => !(key in own) && !key.startsWith("grammar.")).sort();
  writeFileSync(
    path.join(generated, `${language}.ts`),
    `${header}

/** The texts of the client in ${language}, the English one where it has none. ${written} */
export const TEXTS: Readonly<Record<string, string>> = {
${lines.join("\n")}
};

/** The keys of the texts it takes from English. */
export const MISSING: readonly string[] = ${JSON.stringify(missing)};
`,
  );
}
writeFileSync(
  path.join(generated, "bundles.ts"),
  `${header}

/** The texts of every language, for the server and the tests; the browser loads one with \`loaders\`. ${written} */

import type { Bundle } from "../translator";
${languages.map((l) => `import * as ${named(l)} from "./${l}";`).join("\n")}

/** Every language with its texts. */
export const BUNDLES: Readonly<Record<string, Bundle>> = {
${languages.map((l) => `  ${JSON.stringify(l)}: { texts: ${named(l)}.TEXTS, missing: ${named(l)}.MISSING },`).join("\n")}
};
`,
);
writeFileSync(
  path.join(generated, "outage.ts"),
  `${header}

/** The texts of the page shown when nothing else can be, in every language, since it can load none. ${written} */

import type { Texts } from "../translator";

/** The texts of \`error.unavailable\` and of trying again, by language. */
export const OUTAGE: Readonly<Record<string, Texts>> = ${JSON.stringify(
    Object.fromEntries(languages.map((l) => [l, Object.fromEntries(OUTAGE.map((key) => [key, bundles[l]?.[key] ?? english[key] ?? key]))])),
    null,
    2,
  )};
`,
);
writeFileSync(
  path.join(generated, "loaders.ts"),
  `${header}

/** How the browser loads the texts of a language, each in a file of its own. ${written} */

import type { Texts } from "../translator";

/** The texts of each language, loaded when asked for. */
export const LOADERS: Readonly<Record<string, () => Promise<Texts>>> = {
${languages.map((l) => `  ${JSON.stringify(l)}: async () => (await import("./${l}")).TEXTS,`).join("\n")}
};
`,
);
