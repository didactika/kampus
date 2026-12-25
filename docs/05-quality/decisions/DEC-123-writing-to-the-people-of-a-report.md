---
id: DEC-123
status: accepted
---

# DEC-123 Writing to the people of a report is writing to each of them

- Date: 2026-12-25
- Context: Whoever reads that twelve people have not handed in their work wants to write to them. A list of who has not done something is about each of them and is nobody else's business, and a button that writes to many is also a way to fill the inboxes of a campus.
- Options considered:
  - A group conversation with all of them. Each would learn who the others are and, by the message, what they have in common.
  - A notification of the platform. It has nowhere to be answered, and says that a machine is counting.
  - The same message in the direct conversation with each (chosen).
- Decision:
  - The page sends what the report is narrowed by, never a list of accounts; the server reads the report again with the rights of the writer.
  - `Notify::write_to_each` opens the conversations there are not and writes the messages in a few statements, whoever the caller is, and applies the rules of messages: the rule of the campus, the blocks, and who may sign in. Those left out are counted.
  - It takes a permission of its own, `notify.message.many`, checked in the place of the report, 500 people for each message and 1,000 messages within an hour. An API token does not write in the name of a person.
  - The message carries nothing of the report.
- Consequences: The answers arrive one by one, in conversations that go on. The writer cannot be told whom the message did not reach, only how many: naming them would tell who blocked them.
- Affected artifacts: `kampus-notify`, `kampus-reports`, `kampus-tasks`, [reports](../../00-domain-model/reports.md), [UC-102](../../01-requirements/use-cases/writeToReport/README.md).
