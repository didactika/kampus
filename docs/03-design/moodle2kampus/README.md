---
id: DESIGN-MOODLE2KAMPUS
status: accepted
origin: requirements
sourceOfTruth: model
---

# moodle2kampus

The converter of plugins (RF-101, DEC-006, DEC-095): a program of the command line, `tools/moodle2kampus`, that reads a plugin of Moodle and says what it is, what it holds and what each thing it uses is in Kampus. It never runs anything of the plugin.

```sh
cargo run -p moodle2kampus -- analyse <folder or zip>                 # for people
cargo run -p moodle2kampus -- analyse <folder or zip> --format json   # for programs
cargo run -p moodle2kampus -- convert <folder or zip> --out <folder>  # a plugin of Kampus and its report
cargo run -p moodle2kampus -- convert - --zip < sent.zip > given.zip  # the same for another program: from a zip to a zip
cargo run -p moodle2kampus -- finish <plugin> --work <folder>/work    # what waits for somebody, with an assistant or without it
cargo run -p moodle2kampus -- suite <plugins> --out <folder>          # many plugins: converted, built and installed
```

## Parts

| Part | Folder | What it does |
| --- | --- | --- |
| Source | `src/source` | Reads a folder or a zip into memory. At most 20,000 files, 8 MiB of each and 256 MiB of all; paths that leave the package, repeated paths and links are refused or left out. The plugin is the folder of the version file that is least deep. A folder inside it with a version file that names a component is another plugin: it is left out, and a note asks to convert it on its own |
| PHP | `src/php` | Reads PHP into a small tree with the names of the classes resolved, and works out the fixed values of a declaration without running it. A broken file is read as far as it can be, with the lines it was not |
| Equivalences | `equivalences.toml`, `src/equivalence` | What each thing of the platform is in Kampus |
| Analysis | `src/analysis` | What the plugin says of itself, the role of each file, its functions, classes and callbacks, and every use of the platform with its file, its line and its equivalence |
| Model | `src/model` | What the plugin is in Kampus, in the terms of Kampus and without the form of either kind of plugin: who it is, its tables, permissions, settings, events, listeners, jobs, notifications, operations, caches, personal data, texts and views, with a note for each thing a person has to know |
| Translators | `src/translate` | One for each kind of declaration, from the plugin to the model: [declarations](./declarations.md) |
| Logic | `src/logic` | The functions of the plugin in Rust, those whose steps are certain: [the logic](./logic.md) |
| Writers | `src/write` | From the model to files: a native plugin, which is a crate, or an installable one, which is a package. Both share the texts, the views and the notice of each file |
| Report | `src/report` | What is ready, what is lost and what is left: [the report](./report.md) |
| Work | `src/work` | A package for each function that waits for somebody, and the loop that finishes them and keeps only what passes: [the work that is left](./work.md) |
| Conversion | `src/conversion.rs` | All of it in one step, in memory first and then in a folder or in a zip |
| Suite | `src/suite` | The conversion of many plugins, built, installed and counted: [the suite](./suite.md) |

## For another program

With `-` as the plugin, `convert` reads a zip from its standard input, and with `--zip` it writes in its standard output a zip with the files it would write in a folder: the plugin, its report and its packages of work. The report also goes to the standard error, as Markdown, so that whoever runs it needs not open the zip. When it fails it writes nothing in the standard output, says why in one sentence and ends with an error. It neither writes any file nor needs one, runs nothing but `rustfmt`, and without it leaves the code as it is; the same zip on the same day gives the same bytes.

The zip that comes in is not trusted: a path that leaves it, an absolute one, a name that is not UTF-8, the same file twice and more files or bytes than the limits stop the conversion, and links are left out and said. What it reads is counted as it is unpacked, never as the zip says. Whoever runs the program for others bounds its memory and its time besides, since a source that is written to break a parser may end it.

## The table of equivalences

A row is what the plugin uses, what it is in Kampus, how much work it leaves and what to know:

```toml
{ source = "require_capability()", target = "Access::require", state = "direct" }
```

| Source is written | Stands for |
| --- | --- |
| `name()` | A call of a function |
| `Class`, `$GLOBAL` | Any use of a class or of a global |
| `Class::method()`, `$GLOBAL->method()` | A call of a method |
| `event:class` | An event of the platform, for the observers |
| `callback:name` | A function the platform looks for in the plugin, without the prefix of the plugin |
| `script:module` | A module of the browser |

`*` stands for anything. The row with the exact name is taken first, then the first pattern that fits. The table grows without touching the code; a test asks every row to say something.

| State | What is left to do |
| --- | --- |
| `direct` | Nothing: the same thing with another name |
| `adapted` | To check: the same purpose, done another way |
| `manual` | A person decides |
| `none` | Nothing takes its place: Kampus does not have it or does not need it, and the note says why. When people lose something with it, `lost` says what in words for them |

What the table does not know is told as *unknown* and counts as `manual`. The functions and classes that PHP itself brings are told apart (`data/`), and are not uses of the platform.

## What each type of plugin becomes

| Type | In Kampus |
| --- | --- |
| `mod` | [Activity](../plugins/activity.md) |
| `block` | [Widget](../plugins/widget.md) |
| `format` | [Outline](../plugins/outline.md) |
| `local` | [Local](../plugins/local.md) |
| Any other | A local plugin, `local_<type>_<name>`, with its declarations and its logic, and a note with what its type lacks in Kampus |
