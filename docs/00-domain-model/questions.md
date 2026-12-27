---
id: DOM-QUESTIONS
status: accepted
origin: requirements
sourceOfTruth: model
---

# Question bank

Module `kampus-questions` (level 5, [architecture](../03-design/architecture.md#modules)). A **question bank** holds the questions of a course, or those a category keeps for the courses in it, in folders and with their versions. What a question asks, and how its answer is graded, is of its **type**, which is a plugin ([question plugins](../03-design/plugins/question.md)). Requirement RF-088; decisions DEC-140 and DEC-141.

![Question bank domain model](./questions.svg)

## Entities

| Entity | Level | Definition | Key attributes |
| --- | --- | --- | --- |
| Question folder | 1 | Where the questions of a bank are put in order, in a tree | course or category, name, the one it is in |
| Question | 1 | Something to ask, whatever is changed in it later | type, course or category, folder, tags, whether it is retired |
| Question version | 2 | What a question asks, each time it was changed | number, draft or ready, name, text, mark, feedback to everybody, definition, who wrote it |
| Question type | 1 | What a question is made of and how it is graded | code, parts, right answer |
| Question text | 3 | A text with format of a version, with its files | place, when it may be read: with the question, with the feedback, with the right answer |

## The types there are

| Type | Asks for | Its mark |
| --- | --- | --- |
| `question_description` | Nothing: it is something to read before the questions that follow | None |
| `question_multiple_choice` | One option, or as many as the person wants | Each option gives or takes the part of the mark its writer says; what several add up to never goes below nothing. One option, or some of them, reach the whole mark |
| `question_true_false` | Whether something is true | All or nothing |
| `question_short_answer` | A line of text | The first of the accepted answers that fits decides. `*` stands for anything; capital letters and accents count, or not, as its writer says |
| `question_numerical` | A number, with its unit when there are units | The first of the accepted numbers that is near enough decides, whatever the unit it was written in and with a comma or a point |
| `question_matching` | What goes with each thing | Each thing is worth the same. There may be choices that go with nothing |

## Business rules

| ID | Rule |
| --- | --- |
| RN-360 | A course has a question bank and so does a category. Whoever holds `questions.view` in a course reads its bank and **those of the categories it is in**, and takes questions from them; writing in a bank needs `questions.manage` in that course or that category. A learner reads no bank. A bank somebody may not read answers as one that is not there. |
| RN-361 | A version is a **draft**, which changes as often as needed and nobody is asked, or it is **ready**, and never changes again. Changing a question that is ready makes another version; the one before stays for whoever was asked it. Two people who change the same question at once are told: the second one overwrites nothing. |
| RN-362 | The type checks what it keeps of a question, and nothing is kept when something is wrong: each problem is told with its field. A text with format is sanitised as any other (DEC-024). |
| RN-363 | What somebody who answers receives **tells nothing of the right answer**: neither its mark nor that of each option, nor how many are right. Choices are named by their place in what the person sees, never by what their writer called them; those whose order would tell something, as in a matching, are always mixed. An answer that does not fit is refused without saying whether it is right. |
| RN-364 | What is told about an answer speaks only of what was answered. That something else was right is told only with the right answer. |
| RN-365 | The files of a text go with the versions that name them, and with the last one of them. Whoever reads the bank reads them; a text that names a file of another question gets a copy of its own, once whoever writes it may read that file, and is refused otherwise. |
| RN-366 | A question that is **retired** stays where it is and in what already asks it, and is offered to no other activity. It may be brought back. |
| RN-367 | A question an activity asks is not deleted: whoever tries is told which ones stay. Deleting the others takes all their versions and their files. |
| RN-368 | A folder goes in another one of its bank and never inside itself. Deleting it leaves what it had in the one it was in, so deleting a folder never deletes a question. A bank has 500 folders at most. |
| RN-369 | Copying a question, to the same bank or to another, takes its last version with its files and its tags. The copy is a question apart: changing one does not change the other. |
| RN-370 | A question is tried as whoever answers would see it, and graded, without keeping anything. |
| RN-371 | The bank knows who wrote each version, and nothing else about anybody. Deleting an account takes that name away and leaves the question. |

## Contracts

| Kind | Items |
| --- | --- |
| Service API | `bank`, `add_folder`, `change_folder`, `delete_folder`, `questions`, `question`, `versions`, `add_question`, `change_question`, `move_questions`, `copy_questions`, `retire_questions`, `delete_questions`, `try_question` |
| Contributed by plugins | `Module.question_types`: a type of question ([how to write one](../03-design/plugins/question.md)) |
| Permissions | `questions.view`, `questions.manage` |
| Files | area `questions.content` |
| Personal data | `questions.written` |
| API | [questions.openapi.yaml](../03-design/api/questions.openapi.yaml) |
| Data | [question bank data model](../03-design/data-model/questions.md) |

## Not built

- **Types of question from installable plugins.** The contract is made so that one could: a type receives what it keeps and an answer, both as data, and draws nothing for whoever answers. The [interface of installable plugins](../03-design/plugins/README.md) does not offer it yet.
