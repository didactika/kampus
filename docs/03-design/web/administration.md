---
id: ADMINISTRATION
status: accepted
origin: requirements
sourceOfTruth: model
---

# The administration

How Kampus is administered from the client: where the administration is, how it is organised, and the few kinds of page every part of it is built from, so a new area or a module adds pages without changing the frame or inventing a layout.

## Where it is

The administration lives at `/admin`. The main bar of the campus shows **Administration** to whoever may administer anything in it: change a setting of the campus, or open any of the pages of the map. It is never in the menu of the account, which holds what belongs to the person (their account, their language, their preferences).

## How it is organised

Above every page are the name of the administration, a search and its **tabs**. A tab is a page of links (`/admin?tab=<tab>`) in **groups**, with a line that says what each page is for. A page inside a tab keeps it open and says over its title the tab and the group it is in. On a narrow screen the tabs that do not fit go into the menu at their end.

A tab shows only the pages the person may open: each page names the permissions that open it, any of which is enough (`needs`, in `web/src/features/admin/sections.ts`). A group without any page is not shown, and neither is a tab without any group. The settings of each module go to the group of what they are about; those of a module the client does not know, which is a plugin, go to *Plugins*. When a page already shows every setting of a module, as the page of grading does with those of the grades, that page is the only entry, and the page of settings is offered only to whoever may not open it (`SHOWN_IN`). A page of settings says so in its name, *Notification and message settings*, so it is not taken for the page of the notifications: `admin.settings.<module>` has that name in each language, and a module without one, such as a plugin, takes `admin.settings.of`. The search finds it by that name or by the name of the module.

| Tab | Groups and pages |
| --- | --- |
| General | The campus (features, languages, terminology); communication (notifications and their settings); privacy (requests, policies, retention, legal holds, its settings); automation (rules, packages) |
| People | Accounts (accounts, system groups); joining and signing in (access methods, their settings); permissions (roles, check access) |
| Courses | Courses and catalogue (categories and courses, catalogue, custom fields); how courses work (the settings of courses, activities, enrolment and progress) |
| Grades | Grading (scales and letters, the settings of the grades) |
| Plugins | Every plugin of the campus, with those of its type, the publishers whose packages it accepts, and the settings of each plugin |
| Appearance | Look and navigation (theme, menus, page templates, their settings) |
| System | Work of the platform (background tasks, scheduled tasks, what could not be done); settings of the platform (files and what supports the campus) |
| Reports | Activity log |

The first tab the person has opens when none is asked for, and tells what needs attention: a task or a reaction that failed, or a plugin that waits for a decision or does not run.

The search finds pages by their name and settings by their name, their help and their key, and leads to the setting itself on its page.

## The kinds of page

Every page of the administration is one of four kinds, each with one layout.

| Kind | What it holds |
| --- | --- |
| List | The head of the page with its main action (Invite, Create); a toolbar with the search and the filters that matter for that list; a table with a column of selection, the columns that tell items apart and one action menu per row; a bar of bulk actions while rows are selected; the pager. A row opens its item. |
| Item | The head with the name, its status and its main actions; tabs for what the item has (profile, roles, enrolments, history); each tab a form or a list. |
| Form | Sections of fields; changes wait in the floating bar until they are saved; leaving with changes asks first. Creating opens a dialog with the few fields needed, and the item page holds the rest. |
| Settings | The settings a module declares, in the sections of their groups. A setting shows its name, what it does and its field; it shows more only when there is something to tell: that it is not saved, inherited, locked, needs a restart, or differs from its default (then the default is said). Its actions (lock for the levels below, take the inherited value again, history) are in its menu. The level (this campus or the whole platform) is chosen at the head of the page when the person may set both. |

Pages say little: a short lead under the title, help where a field needs it, and nothing that repeats what the page already shows.

## People

The list of accounts finds people by their username or email and keeps them by status and kind. From its head a person is invited or created with a password; its menu invites several people at once, from a list written, pasted or read from a file, and creates a service account for an integration. The accounts chosen are suspended, activated, deleted, added to a system group or given a role together, each on its own, and those that could not change say so. The page of a person holds their profile, their picture, their roles, their security and the identifiers other systems give them; the page of a service account holds its API tokens instead of its security. The security of a person is where they are signed in, with a way to sign them out, and their second factors: whoever may (`identity.second_factor.reset`) removes them all at once, after a question that says what follows, for somebody who can no longer give them; one's own are managed in one's account. A token carries only permissions its account holds, and its secret is shown once.

System groups gather people of the whole campus, by hand or by a rule over their profiles, to enrol them together or give them a role. A system group is not removed from the administration, since the enrolments that follow it would end with it.

## Access methods

The ways people join and sign in (registration by email, invitation, identity providers, guests) are listed together under People, each opening its own settings. A module gives a method its settings by declaring them in a group named `method.<name>`; they show on the page of that method and not with the other settings of the module, so a new way to sign in, from a module or a plugin, joins the list.

## Appearance

The theme of a scope sets its colours, typefaces, size, corners, density, motion and scheme with a live preview, and its brand: the logo, wide, shown at the head of every page and of every mail, and the mark, square, shown beside the name of the campus when it has no logo. Each is set for the scope and what is below it, and a scope that sets none shows the one above, or Kampus's.

The terminology says what the campus calls a course, a category, a section, an activity or a material, for one and for several and, in the languages that have it, with its gender: every text of the client uses those words and agrees with them ("Asignatura creada").

## Courses

The tree of categories sits beside the courses of the category chosen. A course or a category dragged onto a category of the tree moves there, last among its siblings, and a category dropped on the tree itself goes to its top; the Move dialog does the same from the keyboard, with a tree to choose from. The courses chosen are published, archived or moved together. A course opens in its [settings](./flow.md#a-course), which are its own and not of the administration: its details (with its custom fields and the identifiers other systems give it) and the settings set in it, with its roles, its permissions and its log in the same tabs. A category has a page here with tabs: its details, the roles given there to people (only the roles that may be given at that level), the permissions changed there for a role, which hold there and below, the settings set at that level and its log. The permissions of a section or of one activity are changed from the editor of the content of the course, by whoever reviews the access of the course and may change permissions in it. In each place only the permissions that mean something there or below are offered.

## Languages and time zone

The site speaks only the languages installed on it. A language is available when the client has texts for it: every module and plugin keeps its own, one file per language in its strings folder, and the shell keeps its own. A language available but not installed is not offered: nobody may choose it, and texts are not written in it. English is the base language: it stays installed, and a text another language lacks is read in English. The Languages page installs and uninstalls the available languages, with how much of each is translated, and chooses the default language, which cannot be uninstalled while it is the default. Both are set for the whole platform, which every campus follows, or for a campus, unless the platform locks them.

The same page gives the campus its time zone (RN-325). While nobody has chosen one it says so: each person reads the time of their device, and days are counted in UTC.

A page of a course is spoken in the language the course is given in, when it is given in one and that one is installed; the bar and the foot around it stay in the language of the person. Any other page is spoken in the language of the profile of the person when it is installed, then in the first language the browser asks for that is installed, then in the default language of the campus.

## Administrators

A role made from an administrator template never loses a permission its template allows: the server refuses it (`access.permission_protected`) and the client shows those permissions locked. Nobody can leave a campus without a person able to give roles in it.

## System

What happened in the campus and what the platform does by itself, in the words of people: every event and every task has its own, from the module that declares it, and what a program said when it failed is shown apart, marked as a technical detail.

- The **activity log** tells what happened, who did it, to whom, with which role when one was given or taken, where and when, the newest first, kept by the person who did it or whom it is about, by what happened and by days. A category has the same log in a tab of its page, and a course in the menu of its tabs, with what happened in them.
- The **background tasks** are followed, repeated when they failed and cancelled before they finish; each tells every time it was tried.
- The **scheduled tasks** tell how often each is done, and are changed by choosing it (every few minutes, every hour, every day, every week) or, for anything else, with the rule as it is written. They are stopped, and done at once.
- **What could not be done** lists the reactions to an event that failed after every attempt, to do them again one by one or all together.

The last three belong to every campus of the installation, so they are only for whoever administers them all; whoever administers some is told so.

## Plugins

Every plugin is in one list, those the campus was built with and those installed from a package, found by name and kept by type, state and origin with how many there are of each. The ones somebody has to look at come first: a version that waits for a decision, one that was disabled because it kept failing, one that cannot start. The first page of the administration says so too. The pages are for whoever manages plugins in every campus of the installation, since a plugin runs in all of them; whoever administers some is told so.

- **Installing and updating** are the same: a `.kplugin` file is dropped or chosen, and it is checked before anything of it runs. A package that is refused says why in plain words, with the detail its publisher needs apart. One that is taken opens the page of the plugin, which says what the version asks to do in plain words, the riskiest first and marked, what its publisher says it needs it for, what is new since the version before and the tables it will keep. It is accepted whole or discarded; meanwhile, the version before goes on.
- **The page of a plugin** says what it is, whose it is and whether its signature was checked, what it may do, how much it keeps and the pages it has, with its failures of the last days in a tab. From its head it is enabled and disabled, and its settings are opened; updating and removing are in its menu. A plugin built with the campus is only looked at.
- **Removing** says how much is lost, offers to disable it instead, and asks to write the name of the plugin.
- **The publishers** are added with their name and their public key, and taken off without touching the plugins that are installed.

Accepting a version, adding a publisher and removing a plugin ask for the password when the last sign-in is not recent.

## How a module adds pages

Settings need no page of their own: a module declares them with a group, and the settings page of the module shows them. A group named `page.<name>` is managed from a page of its own instead (the languages are), and so is a group `method.<name>`. Any other page of a module is a page of its UI module, registered with the area it belongs to, as widgets are registered with their type; the map takes it from the registry, so adding a module adds its pages and the frame does not change.
