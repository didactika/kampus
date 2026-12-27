---
id: DEC-111
status: accepted
---

# DEC-111 Many people are graded with one operation, which the list and the sheet share

- Date: 2026-12-25
- Context: A course may have thousands of people. Opening the work of each to write a number is hours of work when the grades are already known, and many who teach grade in a spreadsheet.
- Options considered:
  - All the grades of a request in one transaction. One locked grade, or one somebody else changed meanwhile, would refuse the other ninety-nine.
  - A sheet that is saved as it is uploaded. A column moved by one line would change every grade before anybody reads it.
  - One operation that keeps each grade by itself and tells what became of it, for the list and for the sheet, which only says what it would change (chosen).
- Decision:
  - **Each grade is a change of its own**, with the versions of the work and of the grade that were read. The same grade sent again changes nothing, so a request whose answer was lost is sent again.
  - **What was said stays.** A grade by itself does not touch the words nor the files, which would be lost without anybody seeing it.
  - **At most 100 in a request**, which takes a second or two; the client sends as many requests as it needs and tells how many went.
  - **The sheet** is a CSV file with the identifier of each line and names of columns that never change with the language, so that one that went out in a language comes back in another. The semicolon and the decimal comma are for the spreadsheets that want them, and both ways are read back.
  - **The file with the work** is made as it is sent, from the content of the files, without writing it anywhere first: its size has no limit of its own.
- Consequences: The history has a line for each grade, as if they were given one by one. The sheet has no words: they are written in the page of the work.
- Affected artifacts: `crates/activity/plugins/assignment`, `crates/files` (the ZIP files of all modules), `crates/common` (CSV files read back), [assignment](../../00-domain-model/assignment.md).
