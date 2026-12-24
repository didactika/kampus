---
id: DEC-121
status: accepted
---

# DEC-121 Who opened what is one line for each person, place and day, with a table of its own

- Date: 2026-12-25
- Context: Whoever teaches asks who has not come in for some days and who opened an activity. A course may have 20,000 people, and every page they open would be a line if it were kept as it happens.
- Options considered:
  - An event for each page opened, read from the log. The log is kept for what changes something, it would grow by what is only read, and each question would count millions of lines.
  - The time of the last sign-in. It says nothing of a course, and with sessions of two weeks little of the campus.
  - One line for each person, place (the course or one of its activities) and day, with the first time, the last and how many (chosen).
- Decision:
  - The visit is noted by the browser once the page is there, in a request of its own. Reading a page never waits for it nor fails with it, and a page the client reads ahead is no visit.
  - The day is the one of the time zone of the campus, a setting of it (`customise.time_zone`), so a report by days says the same to everybody who reads it.
  - Opened again within a minute it is the same visit, and nothing is written.
  - The last time each person was in each course is kept apart, one line for each, so the list of the participants reads it at once and it stays when older visits are removed, for as long as the person takes part.
  - When the account was last in the campus is kept with the account and written every five minutes at most.
  - The step of the schema that brings the visits says since when they are counted. Of whoever has none, the campus says that nothing is recorded since then, never that they did not come in.
- Consequences: The hours of a visit in the middle of the day are not known, only the first and the last. What happened before the update is not known either. A year of a large course is some hundreds of lines for each person who comes in often.
- Affected artifacts: `kampus-activities`, `kampus-identity`, `kampus-customise`, [activities](../../00-domain-model/activities.md), [activities data model](../../03-design/data-model/activities.md).
