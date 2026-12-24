---
id: DEC-093
status: accepted
---

# DEC-093 A course, an activity and the administration have one frame each, with tabs that stay

- Date: 2026-12-24
- Context: The pages of a course were reached from a row of buttons on its first page, and each had a way back to it: going from the participants to the grades took two clicks and lost the place. The content of a course was edited on a page of its own, apart from the edit mode that arranges the blocks around it, and its settings were in the administration, out of the reach of its teachers. The person's own courses were mixed with the whole catalogue. The administration was one list of more than thirty pages. The owner wants the way through the client to be simple above all, and to keep things where people who have taught online expect them.
- Options considered:
  - A side panel in the course, as the administration had, with every page of it.
  - Tabs under a small head on every page of a place, with a menu for what is used less (chosen).
  - Keeping the pages apart and adding shortcuts between them.
- Decision:
  - **A frame per place.** A course, an activity and the administration each have a head and tabs that stay on all their pages. The tabs show what the person may use; what is used less is in *More*. No page of a place has a way back.
  - **One edit mode.** One switch turns the page of a course into its editor, the content and the blocks alike. The editor on a page of its own is retired.
  - **The summary is told once.** The head of the first page of a course has its summary and its dates, so the widget that tells them is no longer required nor placed by default; the content is the one required widget of a course.
  - **The settings of a course are of the course.** They are a tab of it, for whoever may change them, and the administration leads there.
  - **An index at the side** of the course and its activities, open or closed as the person left it.
  - **The person's courses apart from the catalogue,** with a star and hiding, which are of the person and private to them.
  - **Absent means `404`.** A page decides that what it is about exists before anything is sent, so no loading placeholder stands above such a page. A line under the bar tells that the next page is being read.
  - **Old addresses lead to the new ones.**
- Consequences:
  - [The way through the client](../../03-design/web/flow.md) holds the tabs, who sees each, the addresses and the clicks of the usual tasks; a new page of a course, an activity or the administration joins one of its tabs or *More*.
  - The administration takes one click more to reach a page than its side panel did, and the search keeps it at two.
  - The navigation of a course is no longer data of the campus: `menu:course` is not an extension point; a plugin joins an activity with its pages, and a course with a widget.
- Affected artifacts: [the way through the client](../../03-design/web/flow.md), the [web client](../../03-design/web/README.md), the [design system](../../03-design/web/design-system.md), [the administration](../../03-design/web/administration.md), the use cases it names, `customise` (the default menu), `courses` (the courses of a person), the web client.
