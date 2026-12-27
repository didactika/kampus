---
id: UC-120
name: writeQuestion
title: Write a question
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-120 Write a question — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/writeQuestion/README.md) | [Analysis](../../../02-analysis/use-cases/writeQuestion/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/writeQuestion/README.md) | [Tests](../../../04-implementation/use-cases/writeQuestion/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/writeQuestion/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| `Questions::add_question`, `change_question` | service | `crates/questions/src/service/write.rs` |
| `Questions::try_question` | service | `crates/questions/src/service/trial.rs` |
| The texts and their files | service | `crates/questions/src/service/texts.rs` |
| `QuestionTypeDeclaration` of `Module.question_types` | declaration | `crates/module/src/descriptor/question.rs` |
| How choices are mixed, named anew and graded | function | `crates/question/src/play/mod.rs` |
| `POST /api/v1/questions/banks/{scope}/questions`, `PUT /{question}` | API endpoints | `crates/questions/src/http/questions.rs` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| questions.question, question_version | insert, update |
| questions.question_tag, version_file | insert, delete |
| files.file | insert, update |
