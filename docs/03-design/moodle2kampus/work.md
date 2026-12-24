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
| `function` | Its file, its signature, what it does, what calls it, whether it is begun, why the converter stopped and the steps that are left, in words |
| `source` | The code it was in the plugin, with its file and its line |
| `checks` | The tests of the plugin that called it |
| `tables` | The tables it names, with the old and the new name of each column, its type and what it refers to |
| `equivalences` | What it used of its platform and what each thing is in Kampus |
| `helpers` | The signatures of what it can call: what the plugin asks Kampus for, and the functions of its service that it called |
| `tests` | The tests that are expected with it |
| `answer` | The rules of the answer |

The packages hold code of the plugin, with its licence. They are of whoever converts it: they go neither in the converted plugin nor in the repository of Kampus.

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

The functions that are begun go first. For each one:

1. The plugin passes its checks before anything changes; otherwise nothing starts, because a fault that was there would be laid on every answer.
2. The assistant answers a unified diff. Each change is put where the lines it shows are, and not by its line numbers.
3. The answer is refused without building it when it leaves `src`, `tests` and `web`, takes a file or a test away, adds no test, silences a lint or a test, or leaves the function waiting.
4. When no function of a file waits any more, its import of the helper `waiting` goes, and after the last function of the plugin the helper goes too: an answer does not have to.
5. The checks run. When all pass, the answer stays. When one fails, the plugin is put back as it was and the assistant is asked again, with what the check said.
6. When the attempts end, the function waits as before. Its last answer and why it was refused are kept beside its package, in `<function>.refused.txt`.

A function that waits no more is not asked for again, so the command can be stopped and run as many times as needed, and what a person writes by hand counts the same.

## Safety

The checks build and run what an assistant answers, and its answer comes from code somebody else wrote. The command is run where that can do no harm: in a container without credentials, over a plugin that is under version control. Whoever finishes a plugin decides whether its code may be given to a service outside. A function that passes its checks is still read by a person before it is used: the checks say that it builds and does what its tests ask, not that its tests ask enough.

## Structure

| File | What it has |
| --- | --- |
| `src/work/packages.rs` | Gathers the package of each function |
| `src/work/finish.rs` | The loop |
| `src/work/patch.rs` | Reads a diff and puts it on the files |
| `src/work/command.rs` | Runs a command with a limit of time, and stops all it started |
| `src/work/place.rs` | Finds a function in a file |
| `src/work/tidy.rs` | Takes out what only the functions that waited needed |

## The proof

`tests/fixtures/local_keys` is an invented cabinet of keys with two functions the converter leaves. `tests/fixtures/answers/local_keys` has an answer for each one. The tests convert it, finish it with a command that gives those answers and compare the result with `tests/expected/finished/local_keys`, which is a crate of the build: it is compiled, linted and tested with the workspace, and its own tests say what the plugin said in its own.
