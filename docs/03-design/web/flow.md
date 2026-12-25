---
id: WEB-FLOW
status: accepted
origin: requirements
sourceOfTruth: model
---

# The way through the client

How a person moves through the web client: what is always in sight, what each place holds, where each thing is, and how many clicks the usual tasks take. The look of each part is in the [design system](./design-system.md); the administration has its own [page](./administration.md). Decision [DEC-093](../../05-quality/decisions/DEC-093-one-frame-per-place.md).

## Principles

| Principle | What it means |
| --- | --- |
| One frame per place | A course, an activity and the administration each have a head and tabs that stay on every page of theirs. A person changes page within a place with one click, and no page needs a way back. |
| Each thing in one place | A page has one address and one tab. Another place may link to it, never hold it again. |
| Only what the person may use | A tab, an entry of a menu or a switch shows to whoever may use it. Whoever may use one page of a place sees no tabs at all. |
| What is used most is in sight, the rest in *More* | The tabs are few. What is used now and then is in the menu *More*, which also takes the tabs that do not fit. |
| One switch to edit | A page is read or edited. One switch in the bar turns the edit mode on, and the page is edited where it is read. |
| What a person chose stays | The edit mode, whether the index of the courses is open and how the courses are listed stay as the person left them. |
| What is not there says so | An address that leads to nothing, or to something the person may not see, answers `404` with the frame around it. |

## Always in sight

![The bar and a course](./flow.svg)

| Part | Holds |
| --- | --- |
| Bar | The brand, which leads home; the main menu: *Home*, *My courses*, *Catalogue*, and *Administration* for whoever administers something; the switch of the edit mode where the page can be edited; messages and notifications, as icons with the count of what is not read; the help and the appearance; the account |
| Account | The profile, *My grades*, the calendar, the preferences of notifications, the language, signing out |
| Under the bar | A thin line while the next page is read; the bar of *Seen as another role* while it lasts |

The main menu is data of the campus (`customise.main`): a campus that never changed it gets the entries above, and one that arranged its own keeps it. The page that edits it starts from those entries. A page of a course belongs to *My courses* in the menu, or to the catalogue in a campus whose menu does not have it. The foot repeats the places and starts at the edge of the page over it.

## The home

Until a campus or a person arranges it, the home has a welcome, the dates ahead across everything the person follows, their courses in progress with how far they have gone in each, and the latest notifications. Each leads to the page that has the whole of it.

## A course

Every page of a course has the head of the course, small, with where it is in the catalogue and its name, and its tabs. The first page shows the course at full size: its cover, its summary and its dates, told there and nowhere else unless a teacher adds the widget that tells them again.

| Tab | Address | Shows to | Holds |
| --- | --- | --- | --- |
| Course | `/courses/{course}` | whoever enters it | The content and the blocks its teachers arranged |
| Settings | `/courses/{course}/settings` | `courses.course.update` | Its details, and the settings set in it |
| Participants | `/courses/{course}/participants` | `enrol.enrolment.read` | The people, with their last visit for whoever has `activities.visits.view`, the ways in, the requests and the groups |
| Grades | `/courses/{course}/grades` | `records.view_all`: the grades of everyone; `records.view_own`: one's own | The report, the records, the scales and the exports; or the own grades |
| Activities | `/courses/{course}/activities` | whoever enters it | Every activity and material by type, with its section and one's own state |
| Progress | `/courses/{course}/progress` | `progress.view_all` or `progress.manage`: that of everyone; `progress.view_own`: one's own | The report and what completes the course; or the own progress |
| More: Calendar | `/courses/{course}/calendar` | whoever enters it | The dates of the course |
| More: Roles and permissions | `/courses/{course}/permissions` | `access.review` | The roles given in the course, and the permissions changed there |
| More: Activity log | `/courses/{course}/log` | `events.audit.view` | What happened in the course |
| More: Recycle bin | `/courses/{course}/bin` | `activities.module.manage` | The activities deleted, to restore them or remove them for good |
| More: See as another role | a dialog | `access.view_as` | The course as another role sees it |

Whoever does not take part in the course sees its cover and its door, without tabs.

### The index

The course and each of its activities have the index of the course at their side: its sections and activities, with the state of each for the person and the one that is open. A button at the head of the page opens and closes it, and it stays as the person left it, in every course: the cookie `kampus-course-index` of the browser says so, so the server draws the page as it was left. On a narrow screen it opens over the page and closes when an activity is chosen.

### The edit mode

With the edit mode on, the page of the course is edited where it is read:

- The content shows its sections and activities with a handle to drag each, a way to add an activity to each section and a section at the end, and the name of each written in place: a pencil opens the field, Enter or leaving it saves, Escape leaves the name as it was.
- Everything else an activity or a section can have done to it is in one menu: edit its settings, when it opens, move it up, down or to another section, hide or show it, duplicate it, its permissions, delete it. What a person may not do is not in the menu.
- The blocks around the content are added, moved, sized and set up as in any page that is arranged ([design system](./design-system.md)).

There is no other editor of the content of a course: the address it had (`/courses/{course}/content`) opens the course in the edit mode.

## An activity

An activity keeps the head and the tabs of its course, and adds its own under them:

| Tab | Address, under `/courses/{course}/activities/{activity}` | Shows to |
| --- | --- | --- |
| Activity | nothing more | whoever sees the activity |
| The pages its type adds | `/{page}` | whom its type says ([activity plugins](../plugins/activity.md)) |
| Settings | `/settings` | `activities.module.manage` |
| More: Permissions | `/permissions` | `access.review` and `access.override.update` |
| More: Exceptions | `/exceptions` | `activities.exception.manage`, when its type has dates or limits |
| More: Grades given | `/history` | `records.view_all`, when it is graded |

The settings of an activity hold who may open it and what completes it, as well as what its type sets, and are saved together. The same fields open in a dialog from the menu of the activity in the edit mode of the course. Whoever only has the first tab sees no tabs.

## My courses and the catalogue

| Place | Address | Holds |
| --- | --- | --- |
| My courses | `/my-courses` | The courses the person takes part in: in progress, future, past, with a star, or hidden, each view with how many it has. They are searched, ordered and shown as cards or as a list, each with its progress; what is asked stays in the address |
| Catalogue | `/courses` | Every course the campus shows to the person, with its facets and its saved searches |
| My grades | `/my-grades` | The total of the person in each of their courses, each leading to the grades of that course |

A star and hiding a course are of the person: nobody else sees them, and they change nothing of the course.

## The administration

The administration has tabs on top, each with a page of links in groups, and a search that finds any page and any setting from every page of it. The pages keep the tab they belong to and say in which group they are. It is described in [the administration](./administration.md).

## Addresses kept

An address that changed leads to the new one, so links written before still work.

| Before | Now |
| --- | --- |
| `/courses/{course}/content` | `/courses/{course}`, with the edit mode on |
| `/courses/{course}/content/permissions/{item}` | `/courses/{course}/sections/{section}/permissions` or `/courses/{course}/activities/{activity}/permissions` |
| `/admin/courses/{course}` | `/courses/{course}/settings` |
| `/admin/courses/{course}?tab=roles`, `?tab=permissions` | `/courses/{course}/permissions`, with its tab |
| `/admin/courses/{course}?tab=settings`, `?tab=activity` | `/courses/{course}/settings?tab=settings`, `/courses/{course}/log` |

## What does not exist

A course, an activity, a tab or a page of the administration that does not exist, or that the person may not see, answers `404`. A page decides that before the first byte is sent, so nothing above it shows a placeholder while it is read; the line under the bar tells a person that the next page is on its way. A part of a page that is slow and cannot be missing may still arrive later, in its place.

## The usual tasks

Clicks from the home of the person, before this design and with it. Writing is not counted, and opening a course from its card at the home counts as one.

| # | Who | Task | Before | Now | How it is done now |
| --- | --- | --- | --- | --- | --- |
| 1 | Learner | Open an activity of a course | 2 | 2 | Course, activity |
| 2 | Learner | Go from an activity to another that is not the next one | 2 | 1 | The activity, in the index |
| 3 | Learner | See the grades of the course from one of its activities | 2 | 1 | Grades |
| 4 | Learner | Find a course that finished | search among every course | 3 | My courses, Past, course |
| 5 | Teacher | Add an activity to a course | 5 | 5 | Course, edit mode, add, type, save. With the edit mode left on, 4 |
| 6 | Teacher | Hide an activity | 5 | 4 | Course, edit mode, menu of the activity, hide. With the edit mode left on, 3 |
| 7 | Teacher | Change the settings of the activity being read | 4 | 2 | Settings, save |
| 8 | Teacher | Go from the participants to the grades | 2 | 1 | Grades |
| 9 | Teacher | Change the dates of a course | only from the administration | 3 | Course, settings, save |
| 10 | Administrator | Change a setting whose name is known | 2 | 2 | Administration, the result of the search |

One path is longer: a page of the administration takes three clicks (administration, tab, page) where the side panel gave it in two. The tabs hold a few groups each instead of one list of more than thirty pages, so a page is found without reading them all, and the search still takes two.

### By use case

| Actor | Use cases | What changes in their way |
| --- | --- | --- |
| Learner | [Track activity progress](../use-cases/trackActivityProgress/README.md), [view grades](../use-cases/viewGrades/README.md), [view the calendar](../use-cases/viewCalendar/README.md) | The own grades and the own progress have a page each, not only a block the teacher may take away |
| Teacher | [Organise sections](../use-cases/organiseSections/README.md), [add an activity](../use-cases/addActivity/README.md), [copy](../use-cases/copyActivity/README.md), [delete](../use-cases/deleteActivity/README.md), [arrange the page](../use-cases/arrangeLayout/README.md), [enrol](../use-cases/manageEnrolment/README.md) | One switch for the content and the blocks; the settings of the course without the administration |
| Administrator | [Change a setting](../use-cases/changeSetting/README.md), [create a course](../use-cases/createCourse/README.md), [see as another role](../use-cases/viewAsRole/README.md) | Tabs instead of a long side panel; a course has one page of settings, the same for whoever teaches it |
