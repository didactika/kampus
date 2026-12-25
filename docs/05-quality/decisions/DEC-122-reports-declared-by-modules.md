---
id: DEC-122
status: accepted
---

# DEC-122 A report is declared by the module that owns its data, and read in one place

- Date: 2026-12-25
- Context: Whoever teaches and whoever runs a campus ask the same few questions: who has not come in, who took part, who finished, how many came each month, where the storage went. The answers are in six modules, none of which may read the tables of another (DEC-014), and each must be listed, narrowed, paged, checked against permissions and groups, drawn, taken to a file and sent by mail.
- Options considered:
  - A module of reports that reads every table. It is the shortest to write, and it breaks the borders of the modules: each change of a table would break a report far from it.
  - A page and a route for each report in its own module. Eight times the same work, and eight places where separate groups could be forgotten.
  - A declaration for each report in the module of its data, and one module that does the rest (chosen).
  - A language in which people write their own reports. It is a product of its own, and what it may tell each reader has to be checked row by row.
- Decision:
  - `Module.reports` declares a report: its code, where it is read (campus or course), its permission, what it may be narrowed by, its columns by what they hold, and a function that reads one page. Its texts are those of the module.
  - `kampus-reports` checks the permission, finds **once** the people the reader may be told of in the course, checks the choices, and gives them to the function with the time zone of the campus. A report receives the people it may tell of; it does not find them out.
  - Cells say of what kind they are (a person, a share, an instant, nothing recorded since a day), never how they look: the client and the file draw them.
  - A type of activity says who took part in it with `taking_part`, whose rows come from the tables it keeps (`KeptRows::took_part`) and whose people are those of the list of its page (`Roster`).
  - A file is written by a job with the rights of whoever asked at that moment. Nothing is written with those they had when they asked.
  - The person is in the file twice, by name and by account: two people may have the same name.
- Consequences: A module adds a report without a line in the client, in the files or in the mail. What a report cannot say with those columns and filters needs a kind of its own for everybody. Reading a page costs the queries of its module besides three of access and settings.
- Affected artifacts: `kampus-module`, `kampus-reports`, `kampus-activity`, `kampus-activities`, `kampus-progress`, `kampus-identity`, `kampus-users`, `kampus-enrol`, `kampus-courses`, `kampus-files`, [reports](../../00-domain-model/reports.md), [reports data model](../../03-design/data-model/reports.md).
