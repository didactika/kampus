---
id: DEC-125
status: accepted
---

# DEC-125 Who is online, and what is left to do

- Date: 2026-12-25
- Context: Whoever teaches asks who is there now, and whoever studies asks what waits for them. Both answers were in the campus, spread over the participants, the calendar and the page of each course.
- Options considered:
  - To keep who is connected, with a signal from every open page each minute. It is exact, writes once a minute for each person of the campus, and tells more of people than anybody asked for.
  - To take it from the last visit to the course, which is already kept (DEC-121), and call online whoever opened something within five minutes (chosen).
  - To show who is online to everybody in the course, or to give it a permission of its own.
  - To show it to whoever already sees the people of the course, and let each person choose not to be shown (chosen).
  - To put what is left to do into the dates ahead. They tell what comes, done or not; what has no date would be missing, and what is done would be in it.
- Decision:
  - Who is online is a question about the last visits, asked when the page is opened. Nothing more is kept and nobody is told who looked.
  - It is told to whoever holds `enrol.enrolment.read`, with their groups respected. Whoever chose not to be shown is not counted either: a count that does not agree with the list would tell of them. The choice is in the account, under Privacy.
  - What is left to do holds only what the person can do now, so everything in it can be opened. What is due comes first, what is late too, since it is what waits most.
  - Both are widgets that a campus, a course or a person adds where they want them. The home and the page of a course that nobody arranged stay as they are: the dates ahead and the progress already are in them, and a page with less is read sooner.
- Consequences: Somebody who reads one page for a quarter of an hour is not told as online after five minutes, and the widget says within how many minutes it looks. Who is in the campus but in no course is not told at all.
- Affected artifacts: `kampus-activities`, `kampus-progress`, `crates/widget/plugins/online`, `crates/widget/plugins/unfinished`, [UC-104](../../01-requirements/use-cases/seePeopleOnline/README.md), [UC-105](../../01-requirements/use-cases/seeWhatIsLeft/README.md).
