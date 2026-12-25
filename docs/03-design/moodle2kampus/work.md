---
id: DESIGN-MOODLE2KAMPUS-WORK
status: accepted
origin: requirements
sourceOfTruth: model
---

# The work that is left

The functions the converter does not write whole ([the logic](./logic.md)) are finished by a person, or by an assistant that a command gives, with the same material and the same checks (DEC-102).

## The packages

`convert` leaves in `work/<part of the service>/<function>.json` a package for each function of a native plugin that waits. It holds all that whoever writes it needs, so nobody has to read the whole plugin:

| Field | What it has |
| --- | --- |
| `task` | What is asked for, in a sentence |
| `function` | Its file, its signature, what it does, what calls it, the functions it calls that wait too and are finished before it, whether it is begun, why the converter stopped and the steps that are left, in words |
| `source` | The code it was in the plugin, with its file and its line |
| `relies_on` | The constants, the properties and the constructor it relied on, and the functions it called that are not in the converted plugin |
| `called_from` | The places of the plugin that called it, with the lines around: they say how what it answers was used |
| `checks` | The tests of the plugin that called it |
| `tables` | The tables it names, with the old and the new name of each column, its type and what it refers to |
| `names` | The texts, permissions, settings, events, notifications and views it names, with the name of now of each one and what it says, takes or shows |
| `equivalences` | What it used of its platform, what each thing is in Kampus and how that is called |
| `helpers` | The signatures of what it can call: what the plugin asks Kampus for, the functions of its service that it called, with those that wait too, and what makes an error |
| `declarations` | How the code it meets is: the service with its parts and how it is made, the functions that call it now, the rows of its tables, the data the views it names take, and the types of Kampus the signatures name |
| `site` | How a test is written that needs a database and people: its file and what a site for tests offers |
| `may_need` | The lines that may be added to `Cargo.toml` and `version.toml` when the function needs something more of Kampus |
| `may_go` | Whether it may be taken out, with the calls to it, when nothing of it is left to do in Kampus |
| `tests` | The tests that are expected with it |
| `answer` | The rules of the answer |

How Kampus is called is read from its crates when the converter is built, so a package never says a signature that is not there any more. A package tells what the function names; anything else is told by `moodle2kampus offers <name>`, with the name of a type or of a function.

The packages hold code of the plugin, with its licence. They are of whoever converts it: they go neither in the converted plugin nor in the repository of Kampus.

### How complete they are

A package is complete when whoever has only it can finish the function. That is tried and not supposed: ten functions that waited, of ten plugins of others, were taken at random and finished with nothing but their packages. What each one lacked was written down and put in the packages, and the ten were finished again with the new ones. Five were written, with their tests, and five had nothing left to do in Kampus and were taken out; the ten passed the checks of their plugin. Whoever finished them had also made the packages, so this says what a package lacked and not yet that others can do without more.

| What the function did | How it ended | What its package lacked |
| --- | --- | --- |
| Drew a menu | Written | The constants it used, who called it, the keys of its texts, the data its view takes and that an icon is a name |
| Told that somebody opened an activity | Written | The names of the event and of its payload, the signatures of progress, that who asks is a parameter, the lines for `Cargo.toml`, and how a test makes a course module and counts the events |
| Imported grades from an address | Written | Which function it calls waits and goes first, the types of a grade, how an error is made and where the text of a new one goes |
| Asked a server for the fields of its index | Written | The properties and the constructor of its class, the code of the functions it called that were not converted, its settings, and that a password is not one |
| Gave the condition of a search | Written | What the functions of the platform about expressions are in PostgreSQL, and who called it |
| Read the messages of a mailbox | Taken out | The constants and the constructor, and that a function may be taken out |
| Gave the table of the records of use | Taken out | Who called it |
| Gave the address of the proxy | Taken out | That a setting of the installation is not one of the plugin |
| Said whether a tool of the editor is there | Taken out | The names of the permissions |
| Allowed a comment | Taken out | Nothing more |

What a package cannot give is a decision: whether something the plugin did is wanted in Kampus, in which order what has no equal is told to people, and what a view does when it is clicked.

## Finishing a plugin

```sh
# What waits, and why
moodle2kampus finish <folder of the plugin> --work <folder>/work
# With an assistant
moodle2kampus finish <folder of the plugin> --work <folder>/work --assistant '<command>'
```

| Option | What it chooses |
| --- | --- |
| `--assistant <command>` | What writes the functions: it reads a package in its standard input and answers in its standard output |
| `--check <command>` | What an answer has to pass, in the folder of the plugin; it can be given several times. Without it: `cargo fmt`, `cargo clippy --all-targets -- --deny warnings` and `cargo test` |
| `--only <function>` | Only one function, as `manager::add_item`; it can be given several times |
| `--attempts <number>` | How many times each function is tried; 3 |
| `--limit <seconds>` | How long each command may take; 1,800 |

The commands run with `sh`. The assistant receives the package with three things more: `present`, the file of the function as it is; `attempt`; and, from the second one, `refused`, its last answer and why it was not kept.

A function goes after those it calls, and those that are begun go first. For each one:

1. The plugin passes its checks before anything changes; otherwise nothing starts, because a fault that was there would be laid on every answer.
2. The assistant answers a unified diff. Each change is put where the lines it shows are, and not by its line numbers.
3. The answer is refused without building it when it leaves `src`, `tests` and `web`, adds to `Cargo.toml` or `version.toml` a line that is not in `may_need`, takes a file or a test away, adds no test, silences a lint or a test, or leaves the function waiting. A function that `may_go` may also be taken out, without a test.
4. When no function of a file waits any more, its import of the helper `waiting` goes, and after the last function of the plugin the helper goes too, as does a file of the service whose functions all went: an answer does not have to.
5. The checks run. When all pass, the answer stays. When one fails, the plugin is put back as it was and the assistant is asked again, with what the check said.
6. When the attempts end, the function waits as before. Its last answer and why it was refused are kept beside its package, in `<function>.refused.txt`.

A function that waits no more is not asked for again, so the command can be stopped and run as many times as needed, and what a person writes by hand counts the same.

## Safety

The checks build and run what an assistant answers, and its answer comes from code somebody else wrote. The command is run where that can do no harm: in a container without credentials, over a plugin that is under version control. Whoever finishes a plugin decides whether its code may be given to a service outside. A function that passes its checks is still read by a person before it is used: the checks say that it builds and does what its tests ask, not that its tests ask enough.

## Structure

| File | What it has |
| --- | --- |
| `build.rs` | Reads what the crates of Kampus and the site for tests offer |
| `src/work/packages.rs` | Gathers the package of each function |
| `src/work/around.rs` | What is around a function in the plugin: what it relied on, who called it and the names that changed |
| `src/work/offered.rs` | How what Kampus offers is called, and the types it takes |
| `src/work/finish.rs` | The loop |
| `src/work/patch.rs` | Reads a diff and puts it on the files |
| `src/work/command.rs` | Runs a command with a limit of time, and stops all it started |
| `src/work/place.rs` | Finds a function in a file |
| `src/work/tidy.rs` | Takes out what only the functions that waited needed |

## The proof

`tests/fixtures/local_keys` is an invented cabinet of keys with two functions the converter leaves. `tests/fixtures/answers/local_keys` has an answer for each one. The tests convert it, finish it with a command that gives those answers and compare the result with `tests/expected/finished/local_keys`, which is a crate of the build: it is compiled, linted and tested with the workspace, and its own tests say what the plugin said in its own.
