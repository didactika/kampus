---
id: DESIGN-PLUGINS-QUESTION
status: accepted
---

# Question plugins

A question plugin adds a **type of question** to the question bank: a multiple choice, a number, things to match (DEC-140). Every type, of the core or not, is a plugin of this type, in `crates/question/plugins/<name>`, built on `kampus-question`. The [plugins guide](./README.md) has the rules every plugin keeps; this page adds what a type declares and what the core does with it.

A type says what a question **keeps**, what **parts** it has to answer, which is the **right** answer and how an answer is **graded**. It draws nothing for whoever answers and never sees an attempt: the core draws the parts, mixes the choices, checks that an answer fits, keeps it and decides what is told of it and when.

## Structure

```text
crates/question/plugins/<name>/
├── Cargo.toml                       kampus-question-<name>, kind module; depends on kampus-common, kampus-db,
│                                    kampus-module and kampus-question
├── version.toml                     [requires]: questions
├── src/
│   ├── lib.rs                       pub mod db, model, module, permissions, settings
│   ├── module.rs                    MODULE, named question_<name>, with question_types: settings::questions::QUESTION_TYPES
│   ├── model/mod.rs                 its Definition and its QuestionKind
│   ├── db/steps.rs                  no steps: the bank keeps its questions
│   └── settings/questions.rs        QUESTION_TYPES: its one declaration
├── tests/unit/conformance.rs        the rules of the type, on the descriptor and on some questions
├── tests/unit/grading.rs            what each answer is worth
└── web/strings/en.json, es.json     question_<name>.name and .about, and its own texts
```

## The declaration

A type implements `QuestionKind` on its own structs, and `declare` makes the declaration of it:

```rust
pub const QUESTION_TYPES: &[QuestionTypeDeclaration] = &[declare::<TrueFalse>(
    crate::module::NAME,
    "Whether something is true or false",
    "rule",
    true,
)];
```

| What it gives | Meaning |
| --- | --- |
| `Definition` | What it keeps of a question, besides its name, its text, its mark and what is told to everybody, which every question has. Its schema is published in the reference of the build |
| `check` | Refuses a definition with the fields that are wrong, and leaves it as it is kept |
| `texts` | Its texts with format, each with its **place** (`option:<id>`) and **when it may be read**: with the question, with the feedback or with the right answer. The core sanitises them, keeps their files and gives a file only when its text may be read |
| `parts` | What there is to answer, from the list below, with the choices as they were written |
| `right` | The right answer, or one of them; none when there is none to tell |
| `grade` | The part of the mark an answer is worth, from 0 to 1, how each thing **of what was answered** stands and what is told of it |

| A part asks | For |
| --- | --- |
| `Choose` | One of some choices, or several |
| `Write` | A line of text |
| `Number` | A number, with one of its units when there are some |
| `Pair` | One of some choices for each of some things |

A choice says a text with format, plain words, or a text of the plugin by its key (`question_true_false.true`).

## What the core keeps, whatever the type

- **Names.** A type names its choices as it likes, such as by their identifier. Whoever answers receives them named by their place in what they see, and the answer comes back to the type with its own names. So a name, or the order in which things were written, tells nothing.
- **Order.** A part says how its choices are mixed: never, when whoever asks the question wants it, or always. What goes with each thing of a `Pair` is always mixed.
- **Fit.** An answer that names something that is not there, takes two where one goes or is too long is refused before the type sees it, and the error says nothing else.
- **What is told.** `grade` says what stands right and what does not, and the core decides whether the person may know it yet.

## Checklist

1. `conformance::problems(&MODULE)` and `conformance::sample_problems`, with some questions of the type, are empty: the right answer is worth the whole mark, an empty one is worth nothing, its texts keep their places and its parts keep their names.
2. `parts` holds nothing that tells the right answer: neither a mark, nor how many are right, nor an order that means something without `Mix::Always`.
3. `grade` speaks only of what was answered.
4. Its strings exist in every language of the repository.
5. `tools/repo-check` is green.
