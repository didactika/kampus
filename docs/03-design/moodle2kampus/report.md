---
id: DESIGN-MOODLE2KAMPUS-REPORT
status: accepted
origin: requirements
sourceOfTruth: model
---

# The conversion and its report

```sh
cargo run -p moodle2kampus -- convert <folder or zip> --out <folder>
```

| Option | What it chooses |
| --- | --- |
| `--installable` | A package that a running campus installs, in place of a crate that is built with it |
| `--from <version>` | The version whose tables are in the campus already: each later one is an upgrade step of its own |
| `--kampus <folder>` | The way from the plugin to the repository of Kampus; `../../../..` without it, which is right once the plugin is in `crates/<type>/plugins/<name>` |
| `--publisher <domain>` | Who publishes an installable plugin, as a domain written backwards |
| `--date <day>` | The day written in the files, for a conversion that gives the same twice |

The folder gets `plugin/`, with the plugin; `views/`, with the views that have no place in it yet; `report/`; and, for a native plugin, `work/`, with a package for each function that waits for somebody ([the work that is left](./work.md)). A folder that has a plugin already is refused, because somebody may have worked on it.

## The report

The same report is written three times: `report.html`, a page that needs nothing else, for people; `report.md`, for a task or a pull request; and `report.json`, for programs.

It starts with what somebody who decides about the plugin and does not program has to know, in a few lines: whether it can be used, what is ready, what people lose and what a developer has to do. What people lose comes from `lost` in the table of equivalences, from the events nobody publishes and, in an installable plugin, from what its manifest cannot declare. The data people wrote is never brought, and it says so. The rest is the detail for the developer:

| Part | What it has |
| --- | --- |
| What is left | The hours of each kind of work, the files in each state |
| To do, to check, left out | The notes of the translators and of the writer, each with its file and its line |
| What the platform did for it | What the plugin uses that asks for a decision, what the converter does not know first |
| Functions | Each function that has a place in the plugin: written, begun or to write, and why it stops. It says that the written ones are to be read too |
| Files | Each file of the plugin, its state, what it became and what to know |

A file is **to write** (nothing does what it did), **partly converted** (there is a thing to do about it), **to check**, **converted** or **not needed**.

## The estimate

The hours are a sum of the same simple weights for every plugin (`src/report/estimate.rs`): so many minutes for each function to write and each ten of its lines, to read each one that is written, for each decision, page, test and note. They are given as a span, from 0.7 to 1.5 times the sum, by tens when they are more than a hundred. What is done is the time a person would have taken to write what the converter wrote, over the whole. It serves to compare plugins and to see one advance; it is not a promise.
