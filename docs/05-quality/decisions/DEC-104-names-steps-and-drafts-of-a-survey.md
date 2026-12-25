---
id: DEC-104
status: accepted
---

# DEC-104 An anonymous response belongs to nobody, and the questions of a survey are saved together

- Date: 2026-12-24
- Context: People say what they think only if they believe that nobody will know it was them. A survey is also long: it has steps, questions that only some are asked, and it is answered in more than one sitting.
- Options considered:
  - Keep who gave each response and hide it. Whoever reads the database, a file of a course or a page with a fault would know it, and the promise would be only of the screen.
  - Keep the name until the survey closes, to let the answers change. During those weeks it is not anonymous.
  - Keep that somebody answered apart from what was answered, with nothing that joins them (chosen).
- Decision:
  - **Without names from the start.** A new survey is anonymous. Its responses have neither person nor moment, and identifiers that do not tell in which order they came. Who answered is kept apart, for the progress, the reminders and not to answer twice. What that costs is said where it matters: nobody changes an anonymous response, and deleting one gives no turn back. Once somebody answered, it stays as it was promised to them.
  - **Few answers.** Those of fewer than three people are not shown to anybody in an anonymous survey, and it is not split by group, which would make few of many. Learners never read the texts of others, since a way of writing is known.
  - **They come in by groups.** The progress of a course tells who has just answered, so a response that came in alone would be known by reading the survey before and after it. In an anonymous survey a new one waits, and nothing tells it, until those of three people wait: then they come in together, in the transaction of the third. How many there are is told, with why they wait. Three responses of one person are not those of three. Once nobody may answer any more, neither by the dates of the survey nor by an exception, those that still wait come in with the others, and to open it again does not send them back. While any waits, no question or option is taken away: to refuse only those with answers would tell what was answered. In a survey that closes with fewer than three people in all, nothing is ever told.
  - **What depends on an answer** depends on one option of a question before it, which covers what is asked in practice and is chosen from one list. There are no expressions.
  - **Steps are sections.** What stands between questions is a section, that starts a step and has a title, or a text. There is no page break apart.
  - **All the questions are saved at once**, with the version they were read with. Moving, copying and depending are changes to the list, and somebody who prepares it sees it whole before anybody else does.
  - **The draft** is a row of its own, that only its person reads and that goes when the answers are sent.
  - **Reminders** are for everybody who is missing, once a day, and tell how many and not who. In an anonymous survey nobody reads the list of who answered.
  - **Questions to be used again** are templates of a course, a category or a campus, and files. There is no survey shared by several courses: each has its own, with its own answers.
- Consequences: Whoever holds the database itself, with its logs, may still compare the moments of what is written in one transaction; the platform gives nobody that comparison. What goes out with the backup of a course has everything, with the mark of what waits, so it is for whoever keeps the site and not for its teachers. Two ways to a small group stay. When the survey closes, by its date or by hand, the one or two that waited come in without a third, so whoever had read it just before sees which those are; the guide says it, and the other choice was to lose them. And a teacher who enrols people of their own to answer it fills the groups with what they know. A teacher who wants to know who said what has to say so before asking.
- Affected artifacts: `crates/activity/plugins/survey`, [survey](../../00-domain-model/survey.md), [data model](../../03-design/data-model/survey.md).
