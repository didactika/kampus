---
id: DOM-FORUM
status: accepted
origin: requirements
sourceOfTruth: model
---

# Forum

The people of a course talk: they ask, answer and comment, whoever teaches announces, and everybody finds what they have not read. It is a type of activity in a plugin of this repository (`activity_forum`), so everything of [activities](./activities.md) holds for it: place, visibility, conditions, permissions, exceptions, groups, copy, bin, export and progress. This document has only what is its own. Requirement RF-052; decisions DEC-105 to DEC-108.

![Forum domain model](./forum.svg)

## Entities

| Entity | Level | Definition | Key attributes |
| --- | --- | --- | --- |
| Forum | 1 | Where the people of a course talk about something | kind, until when it is written in, how many messages each person may write |
| Discussion | 2 | Something somebody started, with everything said about it | title, group, last message, whether it goes first, whether it is closed |
| Message | 3 | What somebody says, in answer to another or as the first | number, text, files, whether it is for one person alone |
| Version | 4 | What a message was before a change | text, title, names of its files, who left it so and when |
| Reading | 2 | Up to which message of a discussion a person has read | number |
| Following | 2 | What a person wants to be told of | in a forum, of what; in a discussion, whether they are; in all, whether it is once a day |
| Participation | 2 | How much a person took part | discussions started, answers given, last moment |

## Kinds

| Kind | Who starts discussions | Who answers |
| --- | --- | --- |
| `discussions` | Anybody, or each person one at most | Anybody |
| `announcements` | Whoever leads the forum | Nobody, or anybody when its teacher says so |
| `single` | Nobody: there is one, about what the instructions of the activity say | Anybody |
| `questions` | Whoever leads the forum | Anybody, and each person reads the answers of the others once they gave theirs |

## Business rules

| ID | Rule |
| --- | --- |
| RN-340 | A forum is of one of four kinds, which say who starts its discussions and who reads what. Once something was written, one that is a single discussion does not become another kind, nor another kind becomes a single discussion. |
| RN-341 | A discussion is of a group or of everybody. Where groups work apart, each person reads those of their groups and those of everybody, and writes only in those of their groups; where they see each other, reads all of them and writes in those of everybody too. Whoever has `courses.groups.access_all` reads and writes in all. The same discussion may be started for several groups: each has its own, with its own files. One of a group that was deleted is read only by whoever sees every group. |
| RN-342 | In a forum of questions, the answers of others wait for the one of the person, and nothing tells that there are any: neither how many, nor who wrote last and when, nor the order of the list, nor what is new, a search or a file. Whoever may no longer answer, because the forum or the discussion is closed or its course is archived, reads them all. |
| RN-343 | The messages of a discussion are numbered one after another. Each answer goes under the message it answers, and all that hangs from the same answer to the discussion is read after it, the oldest first. The number is given with the discussion held, so two people who write at once get one each; it is told to nobody, as a missing one would tell of a message they do not read. The place of a message is counted among those the person reads. |
| RN-344 | What a person has read of a discussion is one number, up to which nothing is left for them. It moves on with what they were shown and never goes back, and stops before the first message they were not shown. What they wrote themselves is read. What they have not read is counted up to one hundred. |
| RN-345 | Whoever wrote a message changes it, or deletes it while nobody answered it, for the minutes of the setting `activity_forum.edit_minutes`, which comes down from the campus and its categories to the course, and while they may write. Whoever has `activity_forum.message.manage` does it at any time. A changed message says when and, if it was not its author, by whom; what it was before is read by whoever has that permission. A message with answers that is deleted leaves its place, without its text, what it was before and its files; with the one that starts a discussion goes all of it. |
| RN-346 | Whoever has `activity_forum.message.answer_privately` may answer one person alone. Only the two of them and those with that permission read such an answer, nobody answers it, and nothing tells the others that it is there. |
| RN-347 | Nobody writes after the date the forum closes, nor in a discussion that was closed or in which nobody wrote for the days the forum says, except whoever has `activity_forum.discussion.close`. A forum may limit how many messages each person writes in some hours; whoever leads it has no limit. |
| RN-348 | Whoever has `activity_forum.discussion.pin` keeps a discussion before the others. The rest go by their last message. |
| RN-349 | A search finds the messages with all its words, whatever their accents and capitals, among those the person reads: the latest fifty. |
| RN-350 | To start a discussion or to answer counts as handing in for the progress of the activity; when nothing of the person is left, it is undone. |
| RN-351 | The same message sent twice, because the network failed or a button was pressed again, is written once. |
| RN-352 | A person is told of what is written in the discussions they follow; also of each one that starts, or of every message, if they choose so in that forum. The setting `following` says what those who chose nothing are told of, in the discussions of everybody and in those of their own groups. By default: of each announcement everybody, and nobody chooses not to; of each question, everybody who does not choose otherwise; of discussions, whoever follows them. Whoever writes in a discussion follows it, unless they said that they do not want to hear of it. |
| RN-353 | Of a message is told whoever follows it and would find it at that moment: they enter the course, the forum is shown to them and they meet its conditions, the discussion is one they read, and the answer does not wait for theirs. Not whoever wrote it nor whoever has already read it. An answer to one person is told to them alone. It is told once, some minutes after it was written, while its author may still take it back, and never says what was written. |
| RN-354 | Whoever prefers it is told once a day of what happened in all their forums, in one notification with how many messages there are in each discussion, without those they have read since. |

## Main flows

- **Read a forum** (UC-072): its discussions, what is new in each, and what was said about something.
- **Start a discussion** (UC-073), for everybody or for groups.
- **Answer in a discussion** (UC-074), to everybody or to one person alone.
- **Keep a forum in order** (UC-075): what goes first, what is closed and what is deleted.
- **Follow a forum** (UC-076): what each person is told of, and whether once a day.

## Lifecycles

A discussion is open, closed by hand or closed by itself, and is opened again by hand, or by whoever may close it when they write in it. A copy of a forum has its settings, without discussions. Starting it again deletes discussions, readings, participation and what each person followed. With the account of a person go their messages, their readings, their participation and what they followed: a message with answers leaves its place, without its text, its title or who wrote it.

## Customisation (DEC-008)

| What | Where |
| --- | --- |
| Who starts discussions, answers, leads and keeps order | Roles, and the permissions of each activity |
| The name of the type | Terminology layer |

## Contracts

| Kind | Items |
| --- | --- |
| Service API | `Forums`: `forum`, `discussions`, `start`, `messages`, `answer`, `edit`, `delete`, `arrange`, `read`, `read_all`, `search`, `versions`, `follow`, `follow_discussion`, `take_daily`, `tell`, `summarise` |
| API | [forum.openapi.yaml](../03-design/api/forum.openapi.yaml); its settings are those of its course module |
| Settings | `activity_forum.edit_minutes`, of the platform, the tenant, the campus, a category or a course |
| Events | `activity_forum.message_written`, `activity_forum.message_edited`, `activity_forum.message_deleted`, `activity_forum.discussion_deleted`, `activity_forum.discussion_changed`; none says what was written, and those of a message say whether it is for one person and for whom |
| Jobs | `activity_forum.tell`, for each message; `activity_forum.summarise`, every day at 17:00 UTC, which may be changed |
| Notifications | `activity_forum.announcement` and `activity_forum.summary`, also by email; `activity_forum.discussion` and `activity_forum.answer`; each person says by which channels |
| Permissions | `activity_forum.discussion.start`, `activity_forum.discussion.lead`, `activity_forum.discussion.pin`, `activity_forum.discussion.close`, `activity_forum.message.answer`, `activity_forum.message.answer_privately`, `activity_forum.message.manage` |
| Personal data | Messages with their files and what they were before, up to where each discussion was read, what each person follows and how much they took part: given to them and erased with them |
| Data | [forum data model](../03-design/data-model/forum.md) |

## Open questions

| ID | Question | Blocks |
| --- | --- | --- |
| | None | |
