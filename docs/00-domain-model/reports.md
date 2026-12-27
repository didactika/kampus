---
id: DOM-REPORTS
status: accepted
origin: requirements
sourceOfTruth: model
---

# Reports

Module `kampus-reports` (level 6, [architecture](../03-design/architecture.md#modules)). A **report** is a list of what happened, or of where people stand, in a campus or in a course. Each one is declared by the module that owns its data, with what it needs, what it may be narrowed by and its columns; this module lists them for whoever may read them, reads them a page at a time, takes them to a file and sends them each week or month. Requirements RF-082 to RF-085; decisions DEC-122 to DEC-124.

![Reports domain model](./reports.svg)

## Entities

| Entity | Level | Definition | Key attributes |
| --- | --- | --- | --- |
| Report | 1 | A list a module declares, read in a campus or in a course | code, place, permission, filters, columns, whether one may write to its people |
| Report filter | 3 | Something a report may be narrowed by | kind: name, days between two, days gone by, group, activity, which rows |
| Report column | 3 | What the cells of a report hold | key, kind: person, activity, course, words, value, number, share, size, day, month, instant |
| Report export | 2 | A report somebody took to a file | who asked, report, choices, state, File, until when |
| Report schedule | 2 | A report somebody has sent each week or each month | who arranged it, report, choices, how often, the people who receive it, when next |

## The reports there are

| Report | Where | Permission | Declared by | Tells |
| --- | --- | --- | --- | --- |
| `activities.visits` | course | `activities.visits.view` | [activities](./activities.md) | Who opened the course and its activities, day by day, the latest first |
| `activities.absent` | course | `activities.visits.view` | activities | Who takes part and has not opened the course for some days |
| `progress.participation` | course | `progress.view_all` | [progress](./progress.md) | Who took part in an activity and who is expected to and did not |
| `progress.completion` | course | `progress.view_all` | progress | Where everybody stands in the course and when they completed it |
| `users.absent` | campus | `identity.account.read` | [identity](./identity.md) | Who has not been in for some days, the longest away first |
| `users.monthly` | campus | `identity.account.read` | identity | The accounts made each month, and how many until then |
| `enrol.monthly` | campus | `enrol.enrolment.read` | [enrolment](./enrolment.md) | The enrolments made each month, of how many people and in how many courses |
| `courses.storage` | campus | `files.quota.manage` | [courses](./courses.md) | What the files of each course take, the one that takes most first |

## Business rules

| ID | Rule |
| --- | --- |
| RN-326 | A report is offered, in a campus or in a course, to whoever holds its permission **there**, and is read with their rights at that moment, page by page. A view as another role reads what that role reads. |
| RN-327 | A report of a course tells only of the people its reader may look at: in separate groups, without `courses.groups.access_all`, those of their own groups, whatever the report. An activity the reader does not see is not in it, not even by its title. |
| RN-328 | What was not recorded is told as such: of whoever has no visit a report says that nothing is recorded, and since when, and never that they did not come in (RN-322). |
| RN-329 | Each type of activity says who **took part** in it: in an assignment, whoever handed it in; in a choice, whoever chose something; in a survey with names, whoever answered. Of a type that does not say, and of an anonymous survey, a report tells who opened it, and names it so: opening an activity is never told as taking part. Who opened it is told only to whoever holds `activities.visits.view`. |
| RN-330 | Taking a report to a file needs `reports.export` besides the permission of the report. The file is written in the background with what the person may read **when it is written**, in their language and with the hours of the campus; one that cannot be written says why and stops no other. Only whoever asked reads it, while they may still read the report, and it goes after a week. A file and what was asked go together: one that cannot be removed stays with it and is tried again. A person has five files waiting at most, and a file 500,000 rows. |
| RN-331 | The days and the months of a report are those of the time zone of the campus (RN-325). In a report by months a month in which nothing happened is told too, and what was made and deleted since still counts. |
| RN-332 | Whoever holds `notify.message.many` in the place writes to the people of a report of people. The server reads the report again, so the message goes to whoever is in it when it is sent and to nobody the writer may not be told of. Each receives it in their own conversation with the writer, by the rules of messages (RN-153); those it cannot reach are counted and not named. **Neither the message nor its notification says which report it comes from, nor who else received it.** |
| RN-333 | One message goes to 500 people at most, and a person sends 1,000 messages within an hour at most when they write to many. |
| RN-334 | Whoever may read a report and holds `reports.export` has it sent each week or each month to people who may do both **there**, themselves among them: to fifty at most, and twenty reports at most for each person. Only whoever arranged it sees it, changes it and stops it. A view as another role arranges nothing. |
| RN-335 | A report goes on Monday, or on the first of the month, at six in the morning of the campus. It tells of **the week or the month that ended**, when it takes a period, and keeps the rest of what it was narrowed by; one by months goes whole. Each person receives a file of their own, written with their rights at that moment as any other (RN-330), and is told by email and in their notifications, with the way to the report. The email carries no rows. A campus that was stopped on the day sends it once when it is back. |
| RN-336 | Whoever may no longer read the report when it goes receives nothing, and gets it again if they may again; the others receive theirs, and whoever arranged it is told, once each time, who was left out. When whoever arranged it may no longer read it, or nobody is left to receive it, it is sent no more, and they are told. |

## Contracts

| Kind | Items |
| --- | --- |
| Service API | `offered`, `read`, `request_export`, `exports`, `write_to`, `readers`, `schedules`, `arrange`, `rearrange`, `stop_sending` |
| Notification types | `reports.sent`, `reports.not_sent`, `reports.stopped` |
| Contributed by every module | `Module.reports`: code, place, permission, filters, columns and how a page is read ([how to write one](../03-design/module-layout.md#reports)) |
| Contributed by a type of activity | `taking_part`: who took part in a course module ([the contract of an activity](../03-design/plugins/activity.md#who-took-part)) |
| Permissions | `reports.export` |
| API | [reports.openapi.yaml](../03-design/api/reports.openapi.yaml) |
| Data | [reports data model](../03-design/data-model/reports.md) |

## Not built

- **Reports a person makes on their own**, choosing what they tell of and their columns. Meanwhile, whoever needs another cut of a report narrows it, takes it to a file and goes on in a spreadsheet.
- **Reports from installable plugins.** Only the modules and the plugins a campus is built with declare reports: an installable one would need the campus to check, row by row, that it tells nobody what they may not know (RN-327).
