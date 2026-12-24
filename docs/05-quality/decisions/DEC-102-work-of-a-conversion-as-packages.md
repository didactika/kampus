---
id: DEC-102
status: accepted
---

# DEC-102 The work a conversion leaves goes in packages, and only the answers that pass stay

- Date: 2026-12-24
- Context: `moodle2kampus` writes only the functions whose steps have a certain equal in Kampus. The others need somebody who understands what the function did: a person, or a program that writes code. The tool is free software and outlives any of those programs, and what they answer cannot be trusted without looking at it.
- Options considered:
  - A client of the interface of one service: it ties the tool to a company, its prices and its keys, and leaves out whoever cannot send code outside.
  - Giving the whole plugin and letting a program change it freely: nobody can say afterwards which functions are finished, and one bad change spoils the good ones.
  - A package for each function, any command that reads it and answers a diff, and a loop that builds and tests (chosen).
- Decision:
  - The conversion writes a package for each function that waits, with all that is needed to write it. A person and a program use the same one.
  - `finish --assistant '<command>'` gives the package by the standard input and reads a unified diff. The tool knows no service, no key and no name of any.
  - An answer stays only when the function waits no more, a test was added, none was lost, no lint is silenced and every check passes. Otherwise the plugin is put back as it was.
  - What is left is known from the plugin itself, by the functions that wait; there is no file of state that can say something else.
- Consequences: The converter needs no network. Any program can be used by a line of shell, also one that runs in the same machine. The quality of what is finished is that of its tests, so a person reads it before it is used, and the documentation says so. The commands need `sh`.
- Affected artifacts: `tools/moodle2kampus/src/work`, [the work that is left](../../03-design/moodle2kampus/work.md).
