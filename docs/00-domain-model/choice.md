---
id: DOM-CHOICE
status: accepted
origin: requirements
sourceOfTruth: model
---

# Choice

A question with options, to which each person of a course gives an answer: the day of a session, the topic of a project, a place in a workshop. The options may have places, so an answer may be a place kept for somebody. It is a type of activity in a plugin of this repository (`activity_choice`), so everything of [activities](./activities.md) holds for it: place, visibility, conditions, permissions, exceptions, groups, copy, bin, export and progress. This document has only what is its own. Requirement RF-052; decision DEC-103.

![Choice domain model](./choice.svg)

## Entities

| Entity | Level | Definition | Key attributes |
| --- | --- | --- | --- |
| Choice | 1 | The question, with its options and how it is answered | question, whether several may be chosen, whether the answer may change, whether the places left are told, when the results are seen and whether with names |
| Option | 2 | Something that may be chosen | text, places |
| Answer | 2 | That a person chose an option | person, option, when, who chose it for them |

## Business rules

| ID | Rule |
| --- | --- |
| RN-252 | A choice has 100 options at most, each with a text and, if its teacher wants, how many people may choose it. An option that somebody chose is not deleted; its text and its places may change, and with fewer places than answers nobody loses theirs. |
| RN-253 | Whoever has `activity_choice.answer` chooses between the dates that apply to them, one option, or several when its teacher allows it. The options are read before it opens and after it closes. An answer takes the place of the one before, and is taken back, while the choice is open and its teacher lets it change. |
| RN-254 | No option has more answers than places, however many people choose at once: whoever comes when it is full is told so and keeps what they had. An option without places left says it is full; how many are left is told only when its teacher wants. |
| RN-255 | Learners see the results never, once they have answered, once it closes, or always, as its teacher decides; from the start, once they have answered. Without names, they are told only when three people or more have answered, as with fewer it is known what each one chose. In separate groups, a person counts the answers of their own groups. |
| RN-256 | Who chose what is seen by whoever has `activity_choice.answers.view`, of the people whose work they may look at, and by everybody who sees the results when the teacher shows the names. What a person reads before answering says who will see their name: the teachers, or everybody who sees the results too. What they were told does not change afterwards: once somebody has answered, names that were not to be shown are refused, whether by showing them or by showing results that had names and were never seen. They may be hidden at any time, and shown once the answers are taken away. |
| RN-257 | Whoever has `activity_choice.answers.manage` chooses for others, up to 200 at once, at any time and whether or not the answer may change, and takes away what they chose. It is done for all of them or for nobody, the places count too, and the person reads that somebody chose for them. |
| RN-258 | To answer counts as handing in for the progress of the activity; to take the answer back, or to have it taken away, undoes it. |

## Main flows

- **Answer a choice** (UC-067), and read its results when they are shown.
- **See who chose what** (UC-068): find people, choose for them, take away what they chose and take the list to a file.
- **Make a choice**: it is adding an activity (UC-021).

## Lifecycles

A choice is early, open or closed by the dates of each person, which an exception may change (UC-023). An answer has no states. A copy has the options without the answers, starting the choice again deletes the answers, and they go away with the account of the person, since they are no part of the academic record. The answer of whoever left the course stays, with its place, until somebody takes it away.

## Customisation (DEC-008)

| What | Where |
| --- | --- |
| Who answers, sees the answers and chooses for others | Roles, and the permissions of each activity |
| The name of the type | Terminology layer |

## Contracts

| Kind | Items |
| --- | --- |
| Service API | `Choices`: `choice`, `answer`, `choosers`, `answerers`, `answer_for`, `sheet` |
| API | [choice.openapi.yaml](../03-design/api/choice.openapi.yaml); its settings are those of its course module |
| Events | `activity_choice.answered`, `activity_choice.withdrawn` |
| Permissions | `activity_choice.answer`, `activity_choice.answers.view`, `activity_choice.answers.manage` |
| Personal data | What each person chose: given to them and erased with them |
| Data | [choice data model](../03-design/data-model/choice.md) |

## Open questions

| ID | Question | Blocks |
| --- | --- | --- |
| | None | |
