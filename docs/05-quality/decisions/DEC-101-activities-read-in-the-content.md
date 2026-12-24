---
id: DEC-101
status: accepted
---

# DEC-101 An activity without a page is read in the content of the course by the client, not by its plugin

- Date: 2026-12-24
- Context: A label is a text among the activities of a section. A course may have a hundred, on the page that every person opens most, whose weight has a limit (RNF of performance and its budget), and in every layout of the content.
- Options considered:
  - Each layout asks the plugin of each activity what to draw. Any plugin may draw anything there, and the page of a course carries the code of all of them.
  - A type declares that it is read in the content (`inline`), and the client shows its first setting of text with files, as it shows any text a teacher wrote (chosen).
- Decision:
  - `feature::INLINE` says that the course modules of a type have no page of their own. Their text is shown in their place, with the links of all the files of all the texts of the course asked in one request.
  - Their address leads to their place in the content of the course; the way from one activity to the next passes over them, and they are not listed among the activities to open.
  - Being opened is not offered as a rule of their progress: it would be done by opening the course. The mark by hand is.
  - The menu of an activity does not offer to start them again, as nobody does anything in them.
- Consequences: The page of a course asks for no code of a type for it. A type that needs more than a text in the content, such as buttons, is an activity with its page, or a widget.
- Affected artifacts: `kampus-module`, `crates/activity/plugins/label`, the page of a course, [activity plugins](../../03-design/plugins/activity.md), [materials](../../00-domain-model/materials.md).
