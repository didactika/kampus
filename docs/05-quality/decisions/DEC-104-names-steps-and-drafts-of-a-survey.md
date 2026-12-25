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
  - **Few answers.** Fewer than three are not shown to anybody in an anonymous survey, and it is not split by group, which would make few of many. Learners never read the texts of others, since a way of writing is known.
  - **What depends on an answer** depends on one option of a question before it, which covers what is asked in practice and is chosen from one list. There are no expressions.
  - **Steps are sections.** What stands between questions is a section, that starts a step and has a title, or a text. There is no page break apart.
  - **All the questions are saved at once**, with the version they were read with. Moving, copying and depending are changes to the list, and somebody who prepares it sees it whole before anybody else does.
  - **The draft** is a row of its own, that only its person reads and that goes when the answers are sent.
  - **Reminders** are for everybody who is missing, once a day, and tell how many and not who. In an anonymous survey nobody reads the list of who answered.
  - **Questions to be used again** are templates of a course, a category or a campus, and files. There is no survey shared by several courses: each has its own, with its own answers.
- Consequences: Whoever holds the database itself, with its logs, may still compare the moments of what is written in one transaction; the platform gives nobody that comparison. The progress of a course does tell when each person completed the survey, if answering completes it: somebody who read the results before and after one more response could guess whose it is. A survey where that matters is read once it closes. A teacher who wants to know who said what has to say so before asking.
- Affected artifacts: `crates/activity/plugins/survey`, [survey](../../00-domain-model/survey.md), [data model](../../03-design/data-model/survey.md).
