---
id: UC-121
name: arrangeQuestionBank
title: Keep a question bank in order
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-121 Keep a question bank in order — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/arrangeQuestionBank/README.md) | [Analysis](../../../02-analysis/use-cases/arrangeQuestionBank/README.md) | [Design](../../../03-design/use-cases/arrangeQuestionBank/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/arrangeQuestionBank/README.md#tests) |

Design: [README](../../../03-design/use-cases/arrangeQuestionBank/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| `Questions::bank`, `add_folder`, `change_folder`, `delete_folder` | service | `crates/questions/src/service/folders.rs` | yes |
| `Questions::questions`, `question`, `versions` | service | `crates/questions/src/service/read.rs` | yes |
| `Questions::move_questions`, `copy_questions`, `retire_questions`, `delete_questions` | service | `crates/questions/src/service/many.rs` | yes |
| Who reads a bank | service | `crates/questions/src/service/place.rs` | yes |
| `/api/v1/questions/banks/{scope}` and what is under it | API endpoints | `crates/questions/src/http/banks.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Who reads the bank of a category and who writes in it | RN-360, A1 | `crates/questions/tests/integration/banks.rs` | passing |
| Folders in folders, and what one leaves when it is deleted | RN-368, A4 | `crates/questions/tests/integration/banks.rs` | passing |
| Words, tags and how questions stand, a page at a time | main | `crates/questions/tests/integration/writing.rs` | passing |
| Copies with their files and their tags | RN-369 | `crates/questions/tests/integration/many.rs` | passing |
| Moved, retired and brought back | RN-366, A2 | `crates/questions/tests/integration/many.rs` | passing |
| One an activity asks stays | RN-367, A3 | `crates/questions/tests/integration/many.rs` | passing |
