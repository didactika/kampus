---
id: DEC-095
status: accepted
---

# DEC-095 moodle2kampus is a tool of its own that reads PHP with tree-sitter and keeps a tree of ours

- Date: 2026-12-24
- Context: `moodle2kampus` (DEC-006) has to read any plugin, written by anyone, without running it: its PHP, its XML, its templates and its scripts. A plugin with one broken file has to be converted as far as it can be, and the libraries the tool uses have to carry a licence that DEC-085 permits.
- Options considered:
  - `tree-sitter` with `tree-sitter-php`: MIT, alive (release of December 2026), used by editors. It tolerates errors: what it does not understand is a node of its own and the rest of the file is read. Its tree is concrete and without types (chosen).
  - `mago-syntax`: MIT or Apache-2.0, alive, with a typed tree. Its interface changes with almost every release, and few projects outside its own use it.
  - `php-ast`: BSD-3-Clause, young, with one author.
  - `php-parser-rs`: without changes since 2023.
  - Running PHP with its own tokenizer or a parser written in PHP: it makes the tool depend on an installation of PHP, and puts what reads untrusted code one step from running it.
- Decision:
  - The tool is a crate of the workspace outside the server, `tools/moodle2kampus`: it is built, checked and tested with everything else, and nothing of the platform depends on it.
  - PHP is read with `tree-sitter-php` and turned at once into a small tree of our own (`src/php/ast.rs`), with the names of the classes resolved. Everything after it knows only that tree, so changing the parser changes one file.
  - Nothing of a plugin is ever run. Declarations written in PHP are worked out by an evaluator of fixed values, and what depends on the running code is kept as it is written and told in the report.
  - A plugin is untrusted input: its count, its sizes and its paths are limited, links are not followed, and a nesting without end does not stop the tool.
  - What each thing of the source platform is in Kampus is data (`equivalences.toml`), not code.
- Consequences: The analyser was measured, on the machine of a developer, against the 411 plugins of the standard distribution of the source platform: none failed and no file was left unread; its functions and classes are those the tokenizer of PHP counts (99.9 %), and the table knows 98.4 % of the 92,815 uses found. Nothing of those plugins is in the repository, only these counts; every fixture is invented.
- Affected artifacts: `tools/moodle2kampus/`, [its design](../../03-design/moodle2kampus/README.md), `tools/repo-check` (what the tool reads and writes in its tests keeps the notice of its own).
