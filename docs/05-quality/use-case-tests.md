# Tests by use case

Date: 2026-12-24. Scope: the 60 use cases, against the end-to-end tests of the web client (`web/tests/e2e`) and the tests of the server (`crates/*/tests`).

Result: **47 use cases are done in a browser**, against a running Kampus, by at least one end-to-end test; 9 are covered by the tests of the server alone, and 4 are not built in this version. The reason stands beside each one that has no end-to-end test.

## How to read it

An end-to-end test does what a person does, from the page where it starts to what the server keeps. The rules of a use case (who may, what is refused, what happens in every branch) are tested in its module, on the path of [traceability.csv](./traceability.csv); this table names a test of the server only when no end-to-end test covers the use case, or when an important part of it stays out of the browser.

## Table

### Roles and permissions

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-001 grantRole](../01-requirements/use-cases/grantRole/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a role and a permission are given in a category and taken back, and courses chosen are offered a move |  |
| [UC-002 overridePermission](../01-requirements/use-cases/overridePermission/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a role and a permission are given in a category and taken back, and courses chosen are offered a move |  |
| [UC-003 checkPermission](../01-requirements/use-cases/checkPermission/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): the matrix of roles changes a value at once and the check explains why a person may |  |
| [UC-004 defineRole](../01-requirements/use-cases/defineRole/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): the matrix of roles changes a value at once and the check explains why a person may<br>[campus](../../web/tests/e2e/campus.spec.ts): a role opens with its permissions by module, found by their names<br>[campus](../../web/tests/e2e/campus.spec.ts): an administrator keeps the permissions of its template, and people of a role are listed on its page<br>[access](../../crates/access/tests/integration/rules.rs): `roles_come_from_templates_and_reset_only_when_confirmed` | The client changes the roles there are; it does not create one yet |
| [UC-005 viewAsRole](../01-requirements/use-cases/viewAsRole/README.md) | [access](../../crates/access/tests/integration/rules.rs): `view_as_is_read_only_scoped_and_ends` | The client does not offer it yet |

### Identity and accounts

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-006 signUp](../01-requirements/use-cases/signUp/README.md) | [site](../../web/tests/e2e/site.spec.ts): somebody creates their own account once the campus lets visitors do it, and signs in with it<br>[people](../../web/tests/e2e/people.spec.ts): two people accept their invitations, come into a course by its door, talk, and one leaves with a copy of their data |  |
| [UC-007 signIn](../01-requirements/use-cases/signIn/README.md) | [session](../../web/tests/e2e/session.setup.ts): signs in, after refusing a wrong password<br>[second-factor](../../web/tests/e2e/second-factor.spec.ts): whoever must have a second factor and has none sets it up while signing in, and a wrong code never leaves them without a way in<br>[account](../../web/tests/e2e/account.spec.ts): a person who forgot their password chooses another from the email, and the old one no longer opens |  |
| [UC-008 setUpSecondFactor](../01-requirements/use-cases/setUpSecondFactor/README.md) | [account](../../web/tests/e2e/account.spec.ts): an authenticator app is added with its recovery codes, asked for at the next sign-in, and taken away<br>[second-factor](../../web/tests/e2e/second-factor.spec.ts): whoever must have a second factor and has none sets it up while signing in, and a wrong code never leaves them without a way in |  |
| [UC-009 manageAccountLifecycle](../01-requirements/use-cases/manageAccountLifecycle/README.md) | [administration](../../web/tests/e2e/administration.spec.ts): an account is suspended, which closes its sessions and its door, and brought back<br>[campus](../../web/tests/e2e/campus.spec.ts): the page of an account shows where the person is signed in, and several people are invited from a checked list |  |
| [UC-010 editProfile](../01-requirements/use-cases/editProfile/README.md) | [account](../../web/tests/e2e/account.spec.ts): a person writes their name and time zone, and finds them the next time<br>[account](../../web/tests/e2e/account.spec.ts): a picture is chosen, framed and used in the profile, and taken away again |  |
| [UC-047 registerApiClient](../01-requirements/use-cases/registerApiClient/README.md) | [identity](../../crates/identity/tests/integration/rules.rs): `service_accounts_authenticate_only_with_api_tokens`<br>[identity](../../crates/identity/tests/integration/rules.rs): `api_tokens_are_scoped_expiring_and_hashed`<br>[access](../../crates/access/tests/integration/rules.rs): `a_request_with_a_token_does_only_what_the_token_carries` | For integrators: the client does not register clients yet, only the tokens of a person |

### Courses

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-011 manageCategories](../01-requirements/use-cases/manageCategories/README.md) | [courses](../../web/tests/e2e/courses.spec.ts): a category is created under another, renamed, hidden, moved to the top and deleted once it is empty |  |
| [UC-012 createCourse](../01-requirements/use-cases/createCourse/README.md) | [courses](../../web/tests/e2e/courses.spec.ts): a course is created as a draft, given its dates, a field and how its content is presented, published, and deleted after thinking twice |  |
| [UC-013 organiseSections](../01-requirements/use-cases/organiseSections/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a section and a page are added to a course, edited, copied, put in the bin and restored, and the course is left as it was |  |
| [UC-014 manageGroups](../01-requirements/use-cases/manageGroups/README.md) | [courses](../../web/tests/e2e/courses.spec.ts): somebody of the course is put in a group from its card and taken out<br>[campus](../../web/tests/e2e/campus.spec.ts): a way in by hand is added, a person enrolled, changed and put in a group, and everything is taken away again |  |
| [UC-015 chooseCourseLayout](../01-requirements/use-cases/chooseCourseLayout/README.md) | [courses](../../web/tests/e2e/courses.spec.ts): a course is created as a draft, given its dates, a field and how its content is presented, published, and deleted after thinking twice<br>[campus](../../web/tests/e2e/campus.spec.ts): the access methods open their own settings, and the outline of courses is chosen among the installed |  |

### Enrolment

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-016 enrolPeople](../01-requirements/use-cases/enrolPeople/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a way in by hand is added, a person enrolled, changed and put in a group, and everything is taken away again |  |
| [UC-017 selfEnrol](../01-requirements/use-cases/selfEnrol/README.md) | [people](../../web/tests/e2e/people.spec.ts): two people accept their invitations, come into a course by its door, talk, and one leaves with a copy of their data |  |
| [UC-018 manageEnrolment](../01-requirements/use-cases/manageEnrolment/README.md) | [courses](../../web/tests/e2e/courses.spec.ts): somebody who takes part in a course is suspended, comes back, and is given a last day |  |
| [UC-019 linkEnrolmentSource](../01-requirements/use-cases/linkEnrolmentSource/README.md) | [courses](../../web/tests/e2e/courses.spec.ts): a course takes the people of a group of the campus, and those who join it later | Only system groups: a course is not linked to another yet |
| [UC-020 expireEnrolments](../01-requirements/use-cases/expireEnrolments/README.md) | [enrol](../../crates/enrol/tests/integration/rules.rs): `an_ended_enrolment_follows_its_expiry_rule_once` | The system does it, on a schedule; what it does is chosen in *a way in by hand is added…* |

### Activities

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-021 addActivity](../01-requirements/use-cases/addActivity/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a section and a page are added to a course, edited, copied, put in the bin and restored, and the course is left as it was<br>[activities](../../web/tests/e2e/activities.spec.ts): a page and a file of a course are opened from its content, and being seen completes the one that asks for it |  |
| [UC-022 restrictAccess](../01-requirements/use-cases/restrictAccess/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a section and a page are added to a course, edited, copied, put in the bin and restored, and the course is left as it was |  |
| [UC-023 grantException](../01-requirements/use-cases/grantException/README.md) | [activities](../../crates/activities/tests/integration/exceptions.rs): `exceptions_resolve_person_then_groups_then_the_course_module`<br>[activities](../../crates/activities/tests/integration/exceptions.rs): `exceptions_are_replaced_validated_and_limited_to_types_that_support_them` | The client does not offer it yet; the types of this version, a page and a file, have no dates or attempts |
| [UC-024 copyActivity](../01-requirements/use-cases/copyActivity/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a section and a page are added to a course, edited, copied, put in the bin and restored, and the course is left as it was |  |
| [UC-025 deleteActivity](../01-requirements/use-cases/deleteActivity/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a section and a page are added to a course, edited, copied, put in the bin and restored, and the course is left as it was |  |

### Records and progress

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-026 receiveGrade](../01-requirements/use-cases/receiveGrade/README.md) | [records](../../crates/records/tests/integration/structure.rs): `an_activity_declares_one_record_per_grade_and_a_teacher_keeps_what_they_set` | The system does it, when an activity sends a grade; the types of this version, a page and a file, give none |
| [UC-027 configureRecords](../01-requirements/use-cases/configureRecords/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a grade record is added by hand, a grade written in the report, and the record deleted with its grades<br>[grading](../../web/tests/e2e/grading.spec.ts): a scale is added to a course, a record grades with it, and a grade is chosen, shown and taken away<br>[grading](../../web/tests/e2e/grading.spec.ts): a category with records is deleted once they have moved to the one above, and never while something cannot move |  |
| [UC-028 overrideGrade](../01-requirements/use-cases/overrideGrade/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a grade record is added by hand, a grade written in the report, and the record deleted with its grades<br>[grading](../../web/tests/e2e/grading.spec.ts): a scale is added to a course, a record grades with it, and a grade is chosen, shown and taken away |  |
| [UC-029 viewGrades](../01-requirements/use-cases/viewGrades/README.md) | [courses](../../web/tests/e2e/courses.spec.ts): a learner sees their own grade in the course, and whoever grades takes the gradebook away in a file |  |
| [UC-030 trackActivityProgress](../01-requirements/use-cases/trackActivityProgress/README.md) | [activities](../../web/tests/e2e/activities.spec.ts): a page and a file of a course are opened from its content, and being seen completes the one that asks for it<br>[campus](../../web/tests/e2e/campus.spec.ts): a teacher decides the state of a person in an activity and removes the decision, and the person marks it done and takes the mark back |  |
| [UC-031 configureCourseProgress](../01-requirements/use-cases/configureCourseProgress/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a criterion is added to what completes a course and saved, and the course is left as it was |  |
| [UC-032 setProgressException](../01-requirements/use-cases/setProgressException/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a teacher decides the state of a person in an activity and removes the decision, and the person marks it done and takes the mark back |  |

### Files, events and tasks

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-033 uploadFile](../01-requirements/use-cases/uploadFile/README.md) | [files](../../web/tests/e2e/files.spec.ts): a file of a message goes on from where a cut left it, and its reader opens it whole<br>[account](../../web/tests/e2e/account.spec.ts): a picture is chosen, framed and used in the profile, and taken away again |  |
| [UC-034 downloadFile](../01-requirements/use-cases/downloadFile/README.md) | [files](../../web/tests/e2e/files.spec.ts): a file of a message goes on from where a cut left it, and its reader opens it whole<br>[activities](../../web/tests/e2e/activities.spec.ts): a page and a file of a course are opened from its content, and being seen completes the one that asks for it |  |
| [UC-035 retryDeliveries](../01-requirements/use-cases/retryDeliveries/README.md) | [events](../../crates/events/tests/integration/rules.rs): `a_failing_delivery_holds_later_events_of_its_object_dies_and_can_be_replayed` | For operators: the client does not offer it yet |
| [UC-036 reviewAuditLog](../01-requirements/use-cases/reviewAuditLog/README.md) | [events](../../crates/events/tests/integration/rules.rs): `an_audited_event_keeps_an_entry_that_cannot_be_changed` | The client does not offer it yet |
| [UC-042 monitorTasks](../01-requirements/use-cases/monitorTasks/README.md) | [tasks](../../crates/tasks/tests/integration/rules.rs): `a_failing_job_is_retried_then_fails_with_its_error_and_can_be_retried` | For operators: the client does not offer it yet |

### Communication

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-037 setNotificationPreferences](../01-requirements/use-cases/setNotificationPreferences/README.md) | [account](../../web/tests/e2e/account.spec.ts): a person chooses how they are told of something, and the choice is kept |  |
| [UC-038 sendMessage](../01-requirements/use-cases/sendMessage/README.md) | [people](../../web/tests/e2e/people.spec.ts): two people accept their invitations, come into a course by its door, talk, and one leaves with a copy of their data<br>[files](../../web/tests/e2e/files.spec.ts): a file of a message goes on from where a cut left it, and its reader opens it whole |  |
| [UC-039 viewCalendar](../01-requirements/use-cases/viewCalendar/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): an entry is added to the calendar, changed and deleted, and a calendar address is created and revoked<br>[campus](../../web/tests/e2e/campus.spec.ts): one occurrence of an entry that repeats is left out of the calendar and put back |  |
| [UC-040 subscribeCalendar](../01-requirements/use-cases/subscribeCalendar/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): an entry is added to the calendar, changed and deleted, and a calendar address is created and revoked |  |

### Settings, languages and privacy

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-041 changeSetting](../01-requirements/use-cases/changeSetting/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): the administration is found from the bar, searched, and a setting is saved here and inherited again<br>[site](../../web/tests/e2e/site.spec.ts): the sizes of page of the campus are set in its settings and offered by its lists |  |
| [UC-043 exportMyData](../01-requirements/use-cases/exportMyData/README.md) | [people](../../web/tests/e2e/people.spec.ts): two people accept their invitations, come into a course by its door, talk, and one leaves with a copy of their data |  |
| [UC-044 processDeletionRequest](../01-requirements/use-cases/processDeletionRequest/README.md) | [people](../../web/tests/e2e/people.spec.ts): two people accept their invitations, come into a course by its door, talk, and one leaves with a copy of their data<br>[people](../../web/tests/e2e/people.spec.ts): a legal hold is placed on nobody by mistake, how long data is kept is told, and a policy is written before it is published<br>[privacy](../../crates/privacy/tests/integration/deletions.rs): `a_deletion_waits_for_approval_and_then_leaves_a_tombstone` | Every test takes away the people it made with a deletion, so it also runs after each of them |
| [UC-045 chooseLanguage](../01-requirements/use-cases/chooseLanguage/README.md) | [account](../../web/tests/e2e/account.spec.ts): the language chosen in the menu of the account is the one of every page, and of the next sign-in |  |
| [UC-046 manageLanguagePacks](../01-requirements/use-cases/manageLanguagePacks/README.md) | [site](../../web/tests/e2e/site.spec.ts): a language uninstalled is no longer offered, and installed again it is; the base one stays installed |  |

### Customisation and help

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-052 renameTerms](../01-requirements/use-cases/renameTerms/README.md) | [site](../../web/tests/e2e/site.spec.ts): a word of the campus is written its own way and taken back to the one it inherits | The word is kept and inherited; the pages of the client do not use it yet |
| [UC-053 defineCustomField](../01-requirements/use-cases/defineCustomField/README.md) | [administration](../../web/tests/e2e/administration.spec.ts): a field is defined for the courses of the campus and removed<br>[courses](../../web/tests/e2e/courses.spec.ts): a course is created as a draft, given its dates, a field and how its content is presented, published, and deleted after thinking twice |  |
| [UC-054 arrangeLayout](../01-requirements/use-cases/arrangeLayout/README.md) | [home](../../web/tests/e2e/home.spec.ts): a widget of the home moves and resizes with the keyboard, every change is saved at once and the home of the campus stays<br>[home](../../web/tests/e2e/home.spec.ts): a widget is added to the home and its text is written on the widget itself, in the language of the person<br>[campus](../../web/tests/e2e/campus.spec.ts): a course being arranged keeps its content and summary: they move, but are never removed<br>[campus](../../web/tests/e2e/campus.spec.ts): a home template is added empty, given a category as audience, counted, previewed and deleted |  |
| [UC-055 editTheme](../01-requirements/use-cases/editTheme/README.md) | [site](../../web/tests/e2e/site.spec.ts): the colour of the campus changes every page, a value out of its bounds is refused, and the theme above comes back<br>[site](../../web/tests/e2e/site.spec.ts): the logo of the campus is sent from the theme, shown at the head of every page, and taken away |  |
| [UC-056 createRule](../01-requirements/use-cases/createRule/README.md) | [administration](../../web/tests/e2e/administration.spec.ts): a rule is written, switched off, its runs are read, and it is removed |  |
| [UC-057 switchFeature](../01-requirements/use-cases/switchFeature/README.md) | [site](../../web/tests/e2e/site.spec.ts): a feature turned off is refused in every course, and turned on again it works |  |
| [UC-058 shareCustomisation](../01-requirements/use-cases/shareCustomisation/README.md) | [administration](../../web/tests/e2e/administration.spec.ts): the customisation is exported, a package with mistakes is refused telling each of them, and one without them is applied |  |
| [UC-059 openHelp](../01-requirements/use-cases/openHelp/README.md) | [administration](../../web/tests/e2e/administration.spec.ts): the help of the bar leads to the page of the handbook about what is on the screen |  |

### Not in this version

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-048 subscribeWebhook](../01-requirements/use-cases/subscribeWebhook/README.md) | — | For integrators: webhooks are not built yet |
| [UC-049 installPlugin](../01-requirements/use-cases/installPlugin/README.md) | — | Plugins are part of the build in this version; none is installed on a running site |
| [UC-050 managePlugin](../01-requirements/use-cases/managePlugin/README.md) | — | As installPlugin |
| [UC-051 buildPlugin](../01-requirements/use-cases/buildPlugin/README.md) | [widget](../../crates/widget/tests/unit/conformance.rs): `a_plugin_with_one_widget_named_as_itself_keeps_the_rules` | For developers: there is no harness of its own yet; every plugin in the repository runs the conformance tests of its type |
| [UC-060 takeGuidedTour](../01-requirements/use-cases/takeGuidedTour/README.md) | — | Tours are not built yet |

## Rules of the end-to-end tests

| Rule | How |
| --- | --- |
| A test makes what it needs and takes it away, whatever happens | `undo` of `web/tests/e2e/fixtures.ts`: what is told to it runs when the test ends, passed, failed or out of time, with a time of its own; what could not be taken away fails the test |
| Nobody else's profile, home or preferences change | `person` of the same file: somebody made for the test, with a browser of their own, deleted after it |
| What changes the whole site runs alone, after the rest | the project `site` of `web/playwright.config.ts` |
| A test never depends on what the campus holds | when the campus already has what the test would change (a theme, a language, a word), the test is skipped and says why |

## Limits

- The tests run in Chromium only.
- A course deleted from the administration goes at the end of its grace period, so each run of its test leaves one waiting for its day.
- A feature has no way back to the value it inherits, so its test leaves the campus with a value of its own, equal to the one it had.
- An export of grades is not deleted by hand: it goes when it expires, seven days later.
- The end-to-end tests need a running Kampus with a mailbox and are run before a release, not in continuous integration.
