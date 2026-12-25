---
id: DOM-SURVEY
status: accepted
origin: requirements
sourceOfTruth: model
---

# Survey

Questions to the people of a course, answered with their name or without it: how a unit went, what each group needs, what somebody would change. The answers are added up and none is graded. It is a type of activity in a plugin of this repository (`activity_survey`), so everything of [activities](./activities.md) holds for it: place, visibility, conditions, permissions, exceptions, groups, copy, bin, export and progress. This document has only what is its own. Requirement RF-052; decision DEC-104.

![Survey domain model](./survey.svg)

## Entities

| Entity | Level | Definition | Key attributes |
| --- | --- | --- | --- |
| Survey | 1 | The questions of an activity, and how they are answered | anonymous or not, whether it is answered more than once, whether an answer changes, whether learners see the results, version of the questions |
| Question | 2 | What is asked, or what stands between questions | kind, text, whether it has to be answered, options, range, what it depends on |
| Response | 2 | What was answered at once | person and moment, or neither in an anonymous survey |
| Answer | 3 | What a response says to a question | options, number or text |
| Participation | 2 | That a person answered, whatever they said | person, times, last moment |
| Draft | 2 | What somebody has written and not sent | person, answers |
| Template | 1 | Questions kept with a name to be used again | name, scope, questions |

## Kinds of question

| Kind | What is answered |
| --- | --- |
| `choice` | One of its options, or several |
| `rating` | A step of a scale; each has a value, from which its mean comes |
| `number` | A number, from a least to a most when they are given |
| `text` | A text of 500 characters, or of 10,000 with room for several lines |
| `section` | Nothing: it starts a step, and what follows is shown together under its title |
| `note` | Nothing: a text with format, pictures and files |

## Business rules

| ID | Rule |
| --- | --- |
| RN-259 | A survey has 200 questions at most. They are changed all together, by whoever has `activity_survey.questions.manage`, from the version they were read with: whoever comes second is told so and undoes nothing. A question keeps its text of 1,000 characters and up to 100 options. |
| RN-260 | A question, a note or a section may depend on an option of a question with options that comes before it. It is asked when that option was chosen in a question that was asked; with a section goes all it has. What was not asked is not kept, even if it was sent, and need not be answered. |
| RN-261 | Once somebody answered, a question may be reworded, moved or added. One with answers is not deleted and keeps its kind and the options that were chosen. While responses wait (RN-267), none is deleted nor loses an option, whether it has answers or not. |
| RN-262 | A survey is anonymous unless its teacher says otherwise, and that does not change once somebody answered. In an anonymous one, a response has neither person nor moment, nor an identifier that tells either; who answered is kept apart, and only that. |
| RN-263 | Whoever has `activity_survey.answer` answers between the dates that apply to them, once, or as many times as they want when its teacher allows it. With names and once, the answer changes while the survey is open, if its teacher lets it. An anonymous response is never read again by whoever gave it, nor changed. |
| RN-264 | What somebody writes is kept as a draft of theirs, which nobody else reads, until they send it. |
| RN-265 | To answer counts as handing in for the progress of the activity, and to have the last response taken away undoes it. |
| RN-266 | Whoever has `activity_survey.responses.view` reads what the answers add up to: how many chose each option, the mean, the median and the ends of ratings and numbers, and the texts. With names, also by group and one response at a time, of the people whose work they may look at. |
| RN-267 | The results of an anonymous survey are not shown to anybody until three people have answered, and are never split by group. After that, new responses come in together when those of three people wait, or once nobody may answer any more; until then they are only counted. Those that came in never go back to wait. |
| RN-268 | When its teacher allows it, whoever answered sees the results, as numbers and without the texts, once three people have answered. |
| RN-269 | Whoever has `activity_survey.responses.manage` deletes a response, and reminds those who have not answered, once a day and while the survey is open. They are told how many are reminded; each person receives it once. The person whose response with their name was deleted may answer again; that of an anonymous one is not known, so it gives nobody another turn. |
| RN-270 | Questions are kept as a template in the course, its category or the campus, by whoever has `activity_survey.templates.manage` there, with a name that is not taken and 200 at most in each place. They are offered to the surveys below it. Using one adds its questions after those there are, as new ones; the files of its notes do not go with it. |

## Main flows

- **Answer a survey** (UC-069), in one step or several, keeping what is written.
- **Write the questions of a survey** (UC-070), from nothing, from a template or from a file.
- **Read the results of a survey** (UC-071): what the answers add up to, each response, who is missing and the file.

## Lifecycles

A survey is early, open or closed by the dates of each person, which an exception may change (UC-023). A copy has the questions, as new ones, without responses. Starting it again deletes responses, participation and drafts. With the account of a person go their drafts, their participation and the responses with their name; those of an anonymous survey stay, since they are of nobody.

## Customisation (DEC-008)

| What | Where |
| --- | --- |
| Who answers, writes the questions, reads the responses, reminds and keeps templates | Roles, and the permissions of each activity |
| The name of the type | Terminology layer |

## Contracts

| Kind | Items |
| --- | --- |
| Service API | `Surveys`: `survey`, `keep_draft`, `respond`, `results`, `texts`, `participation`, `respondents`, `responses`, `delete_response`, `sheet`, `remind`, `questions`, `set_questions`, `templates`, `template`, `keep_template`, `delete_template` |
| API | [survey.openapi.yaml](../03-design/api/survey.openapi.yaml); its settings are those of its course module |
| Events | `activity_survey.answered` (who answered, never what), `activity_survey.response_deleted`, `activity_survey.questions_changed`, `activity_survey.reminded` |
| Permissions | `activity_survey.answer`, `activity_survey.responses.view`, `activity_survey.responses.manage`, `activity_survey.questions.manage`, `activity_survey.templates.manage` |
| Jobs | `activity_survey.remind` |
| Notifications | `activity_survey.reminder` |
| Personal data | Responses with the name of the person, drafts and which surveys they answered: given to them and erased with them |
| Data | [survey data model](../03-design/data-model/survey.md) |

## Open questions

| ID | Question | Blocks |
| --- | --- | --- |
| | None | |
