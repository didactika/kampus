---
id: DESIGN-MOODLE2KAMPUS-SUITE
status: accepted
origin: requirements
sourceOfTruth: model
---

# The suite

`moodle2kampus suite` tries the converter on many plugins at once. It converts each one, builds them with Kampus, looks at whether they keep the rules of their type, installs each one in a campus and takes it out again. It is how a change of the converter, or of Kampus, is known to do no harm to plugins nobody here has seen.

```sh
cargo run -p moodle2kampus -- suite <folder with plugins> --out <folder>
```

| Option | What it chooses |
| --- | --- |
| `--out <folder>` | Where it writes: `results` with what is known of each plugin, and `build` with the last ones that were built |
| `--kampus <folder>` | The repository of Kampus; the current folder |
| `--size <number>` | How many plugins are built together; 25 |
| `--limit <seconds>` | How long each command may take; 3,600 |

The plugins are the packages of the folder and the folders whose version file names a component, however deep they are. A plugin inside another one is tried on its own, and those that the tests of a plugin invent are left out.

## What is asked of each plugin

| Step | It passes when |
| --- | --- |
| Convert | The converter writes it as a native plugin. One with the name of a plugin that comes with Kampus is not: the two could not be in the same campus |
| Build | Its crate compiles with those of Kampus. One that does not is taken out and the others go on |
| Findings | Clippy says nothing of it, with the lints of Kampus |
| Rules | The conformance of its type finds nothing |
| Install | A campus creates its tables, registers its declarations and its service, and after taking the plugin out nothing of it is left |

The functions are counted in three: written whole, begun and to write. A function that is written whole may still be a small one, or only give a constant, so a high share is not a plugin that is nearly done. That it builds does not say that it does what it did either: that is known by [reading it](./logic.md#how-it-is-known-to-be-right); [the report](./report.md) of each one tells how much is left.

The suite needs the database of the tests, as the tests of Kampus do.

## In parts

The plugins are built in parts, and what is known of each one is written as soon as its part ends. The same command goes on where it was stopped. That file also has what the compiler, the linter and the tests say of the plugin, which is where to look when it does not go through. To try a plugin again, its file of `results` is taken out; to try them all, the folder. The builds of all the parts share `<out>/target`, or the folder `CARGO_TARGET_DIR` names.

At the end it writes a table with the counts by type of plugin, without naming any.

## The last count

From nothing, on the commit `c490021d` of 2026-12-27, with every plugin of one release of the platform. Only the counts are kept.

| Type | Plugins | Converted | Build | Without findings | Keep the rules | Install | Functions whole | Begun | To write |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| activity | 23 | 20 | 20 | 20 | 20 | 20 | 220 | 167 | 3,706 |
| local | 344 | 344 | 344 | 344 | 344 | 344 | 221 | 177 | 2,877 |
| outline | 4 | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 3 |
| widget | 40 | 39 | 39 | 39 | 39 | 39 | 0 | 0 | 19 |
| **All** | 411 | 407 | 407 | 407 | 407 | 407 | 441 | 344 | 6,605 |

- The 4 that are not converted have the name of a plugin Kampus brings: what they do is there already.
- Of 7,390 functions, 441 are whole (6.0 %), 344 are begun (4.7 %) and 6,605 wait with their package (89.4 %). The figure is this one wherever it is said.

## In the repository

The plugins of others are not kept in the repository, neither before nor after they are converted. Those of the tests are invented: a register of loans, a notice, a checklist and a cabinet of keys. The four, and [the set of traps](./logic.md#how-it-is-known-to-be-right), are crates of the build, and `tests/converted` installs them with the same code the suite uses (`tests/converted/tests/support/installs.rs`), so that each change of Kampus is tried on them.
