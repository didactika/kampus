---
id: UC-120
name: writeQuestion
title: Write a question
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-120 Write a question — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/writeQuestion/README.md) | [Analysis](../../../02-analysis/use-cases/writeQuestion/README.md) | [Design](../../../03-design/use-cases/writeQuestion/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/writeQuestion/README.md#tests) |

Design: [README](../../../03-design/use-cases/writeQuestion/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| `Questions::add_question`, `change_question` | service | `crates/questions/src/service/write.rs` | yes |
| `Questions::try_question` | service | `crates/questions/src/service/trial.rs` | yes |
| The texts and their files | service | `crates/questions/src/service/texts.rs` | yes |
| `QuestionTypeDeclaration` of `Module.question_types` | declaration | `crates/module/src/descriptor/question.rs` | yes |
| How choices are mixed, named anew and graded | function | `crates/question/src/play/mod.rs` | yes |
| `POST /api/v1/questions/banks/{scope}/questions`, `PUT /{question}` | API endpoints | `crates/questions/src/http/questions.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| A draft is written over and a ready one gets another version; two people at once | RN-361, A2, A3 | `crates/questions/tests/integration/writing.rs` | passing |
| What is wrong is told by its field and nothing is kept | RN-362, A1 | `crates/questions/tests/integration/writing.rs` | passing |
| Trying a question keeps nothing | RN-370 | `crates/questions/tests/integration/writing.rs` | passing |
| Who reads a file, and a file of another question | RN-365, A4 | `crates/questions/tests/integration/files.rs` | passing |
| What an attempt names and how it is mixed | RN-363 | `crates/question/tests/unit/play.rs` | passing |
| What each answer is worth in each type | main | `crates/question/plugins/<name>/tests/unit/grading.rs` | passing |
