---
id: UC-121
name: arrangeQuestionBank
title: Keep a question bank in order
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-121 Keep a question bank in order — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/arrangeQuestionBank/README.md) | [Analysis](../../../02-analysis/use-cases/arrangeQuestionBank/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/arrangeQuestionBank/README.md) | [Tests](../../../04-implementation/use-cases/arrangeQuestionBank/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/arrangeQuestionBank/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| `Questions::bank`, `add_folder`, `change_folder`, `delete_folder` | service | `crates/questions/src/service/folders.rs` |
| `Questions::questions`, `question`, `versions` | service | `crates/questions/src/service/read.rs` |
| `Questions::move_questions`, `copy_questions`, `retire_questions`, `delete_questions` | service | `crates/questions/src/service/many.rs` |
| Who reads a bank | service | `crates/questions/src/service/place.rs` |
| `/api/v1/questions/banks/{scope}` and what is under it | API endpoints | `crates/questions/src/http/banks.rs` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| questions.folder | select, insert, update, delete |
| questions.question | select, insert, update, delete |
| questions.question_version, question_tag, version_file | insert, delete |
| questions.question_use | select |
| files.file | insert, delete |
