# Tests by use case

Date: 2026-12-24. Scope: the 68 use cases, against the end-to-end tests of the web client (`web/tests/e2e`) and the tests of the server (`crates/*/tests`).

Result: **58 use cases are done in a browser**, against a running Kampus, by at least one end-to-end test; 7 are covered by the tests of the server alone, and 2 are not built in this version. The reason stands beside each one that has no end-to-end test.

## How to read it

An end-to-end test does what a person does, from the page where it starts to what the server keeps. The rules of a use case (who may, what is refused, what happens in every branch) are tested in its module, on the path of [traceability.csv](./traceability.csv); the first table names a test of the server only when no end-to-end test covers the use case, or when an important part of it stays out of the browser.

## Table

### Roles and permissions

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-001 grantRole](../01-requirements/use-cases/grantRole/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a role and a permission are given in a category and taken back, and courses chosen are offered a move<br>[roles](../../web/tests/e2e/roles.spec.ts): a role given for a time ends when it says, and one somebody holds is not deleted |  |
| [UC-002 overridePermission](../01-requirements/use-cases/overridePermission/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a role and a permission are given in a category and taken back, and courses chosen are offered a move<br>[roles](../../web/tests/e2e/roles.spec.ts): what a role may do is changed in one activity from the editor of its course, and follows the role again |  |
| [UC-003 checkPermission](../01-requirements/use-cases/checkPermission/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): the matrix of roles changes a value at once and the check explains why a person may |  |
| [UC-004 defineRole](../01-requirements/use-cases/defineRole/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): the matrix of roles changes a value at once and the check explains why a person may<br>[campus](../../web/tests/e2e/campus.spec.ts): a role opens with its permissions by module, found by their names<br>[campus](../../web/tests/e2e/campus.spec.ts): an administrator keeps the permissions of its template, and people of a role are listed on its page<br>[access](../../crates/access/tests/integration/rules.rs): `roles_come_from_templates_and_reset_only_when_confirmed`<br>[roles](../../web/tests/e2e/roles.spec.ts): a role is made from a template, changed all at once, taken back to its template and deleted<br>[roles](../../web/tests/e2e/roles.spec.ts): what somebody else changed of a role meanwhile is shown before anything is saved over it<br>[roles](../../web/tests/e2e/roles.spec.ts): a role given for a time ends when it says, and one somebody holds is not deleted |  |
| [UC-005 viewAsRole](../01-requirements/use-cases/viewAsRole/README.md) | [view-as](../../web/tests/e2e/view-as.spec.ts): a teacher sees their course as a learner, changes nothing meanwhile, and leaves<br>[view-as](../../web/tests/e2e/view-as.spec.ts): a manager sees a category as a learner in the catalogue and in its courses, and it ends in the course of another<br>[server](../../crates/server/tests/integration/entrance.rs): `a_course_seen_as_a_role_is_read_as_that_role_reads_it` |  |

### Identity and accounts

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-006 signUp](../01-requirements/use-cases/signUp/README.md) | [site](../../web/tests/e2e/site.spec.ts): somebody creates their own account once the campus lets visitors do it, and signs in with it<br>[people](../../web/tests/e2e/people.spec.ts): two people accept their invitations, come into a course by its door, talk, and one leaves with a copy of their data |  |
| [UC-007 signIn](../01-requirements/use-cases/signIn/README.md) | [session](../../web/tests/e2e/session.setup.ts): signs in, after refusing a wrong password<br>[second-factor](../../web/tests/e2e/second-factor.spec.ts): whoever must have a second factor and has none sets it up while signing in, a wrong code never leaves them without a way in, and the campus takes a lost one away<br>[account](../../web/tests/e2e/account.spec.ts): a person who forgot their password chooses another from the email, and the old one no longer opens |  |
| [UC-008 setUpSecondFactor](../01-requirements/use-cases/setUpSecondFactor/README.md) | [account](../../web/tests/e2e/account.spec.ts): an authenticator app is added with its recovery codes, asked for at the next sign-in, and taken away<br>[second-factor](../../web/tests/e2e/second-factor.spec.ts): whoever must have a second factor and has none sets it up while signing in, a wrong code never leaves them without a way in, and the campus takes a lost one away |  |
| [UC-009 manageAccountLifecycle](../01-requirements/use-cases/manageAccountLifecycle/README.md) | [administration](../../web/tests/e2e/administration.spec.ts): an account is suspended, which closes its sessions and its door, and brought back<br>[campus](../../web/tests/e2e/campus.spec.ts): the page of an account shows where the person is signed in, and several people are invited from a checked list |  |
| [UC-010 editProfile](../01-requirements/use-cases/editProfile/README.md) | [account](../../web/tests/e2e/account.spec.ts): a person writes their name and time zone, and finds them the next time<br>[account](../../web/tests/e2e/account.spec.ts): a picture is chosen, framed and used in the profile, and taken away again |  |
| [UC-047 registerApiClient](../01-requirements/use-cases/registerApiClient/README.md) | [identity](../../crates/identity/tests/integration/rules.rs): `service_accounts_authenticate_only_with_api_tokens`<br>[identity](../../crates/identity/tests/integration/rules.rs): `api_tokens_are_scoped_expiring_and_hashed`<br>[access](../../crates/access/tests/integration/rules.rs): `a_request_with_a_token_does_only_what_the_token_carries` | An integration of this version is a service account with tokens of its own, made from the accounts of the campus; applications that act for the people who authorise them (OAuth) come later, with their screen |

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
| [UC-019 linkEnrolmentSource](../01-requirements/use-cases/linkEnrolmentSource/README.md) | [courses](../../web/tests/e2e/courses.spec.ts): a course takes the people of a group of the campus, and those who join it later | Only system groups. Taking the people of another course is described and not built, neither in the server nor in the client; a system group gives the same people to several courses meanwhile |
| [UC-020 expireEnrolments](../01-requirements/use-cases/expireEnrolments/README.md) | [enrol](../../crates/enrol/tests/integration/rules.rs): `an_ended_enrolment_follows_its_expiry_rule_once` | The system does it, on a schedule; what it does is chosen in *a way in by hand is added…* |

### Activities

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-021 addActivity](../01-requirements/use-cases/addActivity/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a section and a page are added to a course, edited, copied, put in the bin and restored, and the course is left as it was<br>[activities](../../web/tests/e2e/activities.spec.ts): a page and a file of a course are opened from its content, and being seen completes the one that asks for it |  |
| [UC-022 restrictAccess](../01-requirements/use-cases/restrictAccess/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a section and a page are added to a course, edited, copied, put in the bin and restored, and the course is left as it was |  |
| [UC-023 grantException](../01-requirements/use-cases/grantException/README.md) | [choice](../../web/tests/e2e/choice.spec.ts): a person who was given more time answers a choice that closed, and the rest do not<br>[activities](../../crates/activities/tests/integration/exceptions.rs): `exceptions_resolve_person_then_groups_then_the_course_module`<br>[activities](../../crates/activities/tests/integration/exceptions.rs): `exceptions_are_replaced_validated_and_limited_to_types_that_support_them` |  |
| [UC-024 copyActivity](../01-requirements/use-cases/copyActivity/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a section and a page are added to a course, edited, copied, put in the bin and restored, and the course is left as it was |  |
| [UC-025 deleteActivity](../01-requirements/use-cases/deleteActivity/README.md) | [campus](../../web/tests/e2e/campus.spec.ts): a section and a page are added to a course, edited, copied, put in the bin and restored, and the course is left as it was |  |
| [UC-061 resetActivity](../01-requirements/use-cases/resetActivity/README.md) | [resources](../../web/tests/e2e/resources.spec.ts): an activity starts again from its menu, after saying what is lost<br>[activities](../../crates/activities/tests/integration/lifecycle.rs): `a_type_hears_of_each_moment_of_the_life_of_its_course_modules`<br>[records](../../crates/records/tests/integration/lifecycle.rs): `a_copy_has_the_records_without_grades_and_a_reset_leaves_them_so`<br>[progress](../../crates/progress/tests/integration/lifecycle.rs): `a_copy_asks_for_the_same_and_a_reset_leaves_nobody_done` |  |
| [UC-062 manageFolder](../01-requirements/use-cases/manageFolder/README.md) | [resources](../../web/tests/e2e/resources.spec.ts): a teacher fills a folder where everybody reads it, and it is downloaded whole<br>[folder](../../crates/activity/plugins/folder/tests/integration/entries.rs): `a_folder_is_moved_with_everything_inside_and_never_into_itself` |  |
| [UC-063 readFolder](../01-requirements/use-cases/readFolder/README.md) | [resources](../../web/tests/e2e/resources.spec.ts): a teacher fills a folder where everybody reads it, and it is downloaded whole<br>[folder](../../crates/activity/plugins/folder/tests/integration/archive.rs): `a_folder_is_not_offered_whole_when_its_teacher_or_the_campus_do_not` |  |
| [UC-064 openLink](../01-requirements/use-cases/openLink/README.md) | [resources](../../web/tests/e2e/resources.spec.ts): a link opens as its teacher chose, and what is not an address is not kept<br>[link](../../crates/activity/plugins/link/tests/integration/links.rs): `an_address_that_could_run_something_is_refused_when_it_is_written` |  |
| [UC-065 allowEmbeddedSites](../01-requirements/use-cases/allowEmbeddedSites/README.md) | [link](../../crates/activity/plugins/link/tests/integration/links.rs): `a_link_is_seen_inside_the_page_only_for_the_sites_of_the_campus` | The setting is changed as any other of the campus, which UC-041 does in a browser; that a site is shown is a test of the server, as the browser tests open no other site |
| [UC-067 answerChoice](../01-requirements/use-cases/answerChoice/README.md) | [choice](../../web/tests/e2e/choice.spec.ts): a learner answers, changes the answer and sees who chose what, and a place is given once<br>[choice](../../crates/activity/plugins/choice/tests/integration/places.rs): `people_who_choose_at_once_never_take_more_places_than_there_are` |  |
| [UC-068 reviewChoice](../01-requirements/use-cases/reviewChoice/README.md) | [choice](../../web/tests/e2e/choice.spec.ts): a teacher sees who is missing, answers for them and takes the list away<br>[choice](../../crates/activity/plugins/choice/tests/integration/others.rs): `a_teacher_chooses_for_others_at_any_time_and_takes_it_away` |  |
| [UC-069 answerSurvey](../01-requirements/use-cases/answerSurvey/README.md) | [survey](../../web/tests/e2e/survey.spec.ts): a learner answers by steps, finds what they wrote and sends it without their name<br>[survey](../../crates/activity/plugins/survey/tests/integration/answering.rs): `an_anonymous_response_has_no_person_and_no_moment_and_cannot_be_changed` |  |
| [UC-070 writeSurvey](../01-requirements/use-cases/writeSurvey/README.md) | [survey](../../web/tests/e2e/survey.spec.ts): a teacher writes questions, one that depends on another, and uses them again from a template<br>[survey](../../crates/activity/plugins/survey/tests/integration/questions.rs): `what_somebody_answered_to_stays_and_the_rest_may_change` |  |
| [UC-071 reviewSurvey](../01-requirements/use-cases/reviewSurvey/README.md) | [survey](../../web/tests/e2e/survey.spec.ts): a teacher reads the results, reminds those who are missing and takes the answers away<br>[survey](../../crates/activity/plugins/survey/tests/integration/results.rs): `an_anonymous_survey_shows_nothing_until_enough_people_answer` |  |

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
| [UC-035 retryDeliveries](../01-requirements/use-cases/retryDeliveries/README.md) | [system](../../web/tests/e2e/system.spec.ts): what could not be done is listed, or said that nothing failed<br>[events](../../crates/events/tests/integration/rules.rs): `a_failing_delivery_holds_later_events_of_its_object_dies_and_can_be_replayed`<br>[server](../../crates/server/tests/integration/operations.rs): `the_reactions_that_failed_are_listed_and_done_again` | A failure is not made in a browser: what is done again is tested in the server |
| [UC-036 reviewAuditLog](../01-requirements/use-cases/reviewAuditLog/README.md) | [system](../../web/tests/e2e/system.spec.ts): the log tells who did what, and keeps to what is asked of it in its address<br>[system](../../web/tests/e2e/system.spec.ts): the log of a course is one of its tabs in the administration<br>[server](../../crates/server/tests/integration/operations.rs): `the_audit_log_is_read_where_someone_may_see_it_with_filters`<br>[events](../../crates/events/tests/integration/rules.rs): `an_audited_event_keeps_an_entry_that_cannot_be_changed` | Taking the log away in a file, and how long it is kept, come with the immutable log of a later phase |
| [UC-042 monitorTasks](../01-requirements/use-cases/monitorTasks/README.md) | [system](../../web/tests/e2e/system.spec.ts): when a task is done is changed in the words of people, and it is done at once<br>[system](../../web/tests/e2e/system.spec.ts): a rule nobody can follow is refused beside the field, and changes nothing<br>[server](../../crates/server/tests/integration/operations.rs): `the_background_work_is_followed_repeated_and_stopped`<br>[tasks](../../crates/tasks/tests/integration/rules.rs): `a_failing_job_is_retried_then_fails_with_its_error_and_can_be_retried` |  |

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
| [UC-045 chooseLanguage](../01-requirements/use-cases/chooseLanguage/README.md) | [account](../../web/tests/e2e/account.spec.ts): the language chosen in the menu of the account is the one of every page, and of the next sign-in<br>[words](../../web/tests/e2e/words.spec.ts): a course is told in the language it is given in and with its own words, and the bar in that of the reader |  |
| [UC-046 manageLanguagePacks](../01-requirements/use-cases/manageLanguagePacks/README.md) | [site](../../web/tests/e2e/site.spec.ts): a language uninstalled is no longer offered, and installed again it is; the base one stays installed |  |

### Customisation and help

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-052 renameTerms](../01-requirements/use-cases/renameTerms/README.md) | [site](../../web/tests/e2e/site.spec.ts): a word of the campus is written its own way and taken back to the one it inherits<br>[words](../../web/tests/e2e/words.spec.ts): a course is told in the language it is given in and with its own words, and the bar in that of the reader | What the server writes by itself, such as a mail, uses the plain word |
| [UC-053 defineCustomField](../01-requirements/use-cases/defineCustomField/README.md) | [administration](../../web/tests/e2e/administration.spec.ts): a field is defined for the courses of the campus and removed<br>[courses](../../web/tests/e2e/courses.spec.ts): a course is created as a draft, given its dates, a field and how its content is presented, published, and deleted after thinking twice |  |
| [UC-054 arrangeLayout](../01-requirements/use-cases/arrangeLayout/README.md) | [home](../../web/tests/e2e/home.spec.ts): a widget of the home moves and resizes with the keyboard, every change is saved at once and the home of the campus stays<br>[home](../../web/tests/e2e/home.spec.ts): a widget is added to the home and its text is written on the widget itself, in the language of the person<br>[campus](../../web/tests/e2e/campus.spec.ts): a course being arranged keeps its content and summary: they move, but are never removed<br>[campus](../../web/tests/e2e/campus.spec.ts): a home template is added empty, given a category as audience, counted, previewed and deleted |  |
| [UC-055 editTheme](../01-requirements/use-cases/editTheme/README.md) | [site](../../web/tests/e2e/site.spec.ts): the colour of the campus changes every page, a value out of its bounds is refused, and the theme above comes back<br>[site](../../web/tests/e2e/site.spec.ts): the logo of the campus is sent from the theme, shown at the head of every page, and taken away |  |
| [UC-056 createRule](../01-requirements/use-cases/createRule/README.md) | [administration](../../web/tests/e2e/administration.spec.ts): a rule is written, switched off, its runs are read, and it is removed |  |
| [UC-057 switchFeature](../01-requirements/use-cases/switchFeature/README.md) | [site](../../web/tests/e2e/site.spec.ts): a feature turned off is refused in every course, and turned on again it works |  |
| [UC-058 shareCustomisation](../01-requirements/use-cases/shareCustomisation/README.md) | [administration](../../web/tests/e2e/administration.spec.ts): the customisation is exported, a package with mistakes is refused telling each of them, and one without them is applied |  |
| [UC-059 openHelp](../01-requirements/use-cases/openHelp/README.md) | [administration](../../web/tests/e2e/administration.spec.ts): the help of the bar leads to the page of the handbook about what is on the screen |  |

### Plugins

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-049 installPlugin](../01-requirements/use-cases/installPlugin/README.md) | [plugins](../../crates/server/tests/integration/plugins.rs): `a_plugin_is_installed_once_its_publisher_is_trusted_and_what_it_asks_for_is_granted` | The pages of the administration for it come next |
| [UC-050 managePlugin](../01-requirements/use-cases/managePlugin/README.md) | [plugins](../../crates/server/tests/integration/plugins.rs): `a_new_version_takes_its_place_with_its_tables_and_anything_else_is_refused`, `a_plugin_is_removed_with_its_tables_once_it_is_confirmed_and_comes_back_empty`, `a_plugin_that_keeps_failing_is_disabled_and_whoever_manages_plugins_is_told` | As installPlugin |

### Not in this version

| Use case | Tests | Note |
| --- | --- | --- |
| [UC-048 subscribeWebhook](../01-requirements/use-cases/subscribeWebhook/README.md) | — | Webhooks come with the phase of integrations, after the plugins: nothing sends them yet, so there is no screen either |
| [UC-051 buildPlugin](../01-requirements/use-cases/buildPlugin/README.md) | [widget](../../crates/widget/tests/unit/conformance.rs): `a_plugin_with_one_widget_named_as_itself_keeps_the_rules` | For developers: there is no harness of its own yet; every plugin in the repository runs the conformance tests of its type |
| [UC-066 convertPlugin](../01-requirements/use-cases/convertPlugin/README.md) | [cli](../../tools/moodle2kampus/tests/unit/cli.rs): `a_conversion_writes_the_plugin_and_its_report_and_never_over_another`<br>[work](../../tools/moodle2kampus/tests/unit/work.rs): `a_plugin_is_finished_to_its_last_function`<br>[installed](../../tools/moodle2kampus/tests/converted/tests/integration/installed.rs): `each_plugin_installs_and_leaves_nothing_behind` | For developers: a program of the command line, without a screen |
| [UC-060 takeGuidedTour](../01-requirements/use-cases/takeGuidedTour/README.md) | — | Tours come with the help inside the product, in a later phase; the help of every page opens the handbook meanwhile |

## Alternative flows

What happens when a step goes another way, or a rule refuses it, is tested in the server, on every change. A flow without a row is only in the browser, or is in the next table.

| Use case | Flow | What happens | Tests |
| --- | --- | --- | --- |
| UC-001 grantRole | A1 | The same role given again takes the period asked for | [access](../../crates/access/tests/integration/rules/renewals.rs): `a_role_given_twice_is_one_grant_with_the_period_of_the_last`<br>[access](../../crates/access/tests/integration/rules/renewals.rs): `a_grant_that_ended_does_not_block_a_new_one` |
| UC-001 grantRole | A2 | The role is not for that place, or not of that campus | [access](../../crates/access/tests/integration/rules.rs): `granting_needs_the_permission_an_allowance_and_an_assignable_kind`<br>[access](../../crates/access/tests/integration/rules.rs): `a_role_is_granted_only_in_the_campus_it_belongs_to` |
| UC-001 grantRole | A3 | A role a module gave is taken away only by the module | [access](../../crates/access/tests/integration/rules.rs): `a_module_owns_the_grants_it_makes` |
| UC-002 overridePermission | A1 | Somebody changed it meanwhile | [access](../../crates/access/tests/integration/rules/renewals.rs): `an_override_changes_only_from_the_version_someone_read` |
| UC-002 overridePermission | A2 | A campus always has somebody who manages it | [access](../../crates/access/tests/integration/rules.rs): `a_campus_is_never_left_unmanaged`<br>[access](../../crates/access/tests/integration/rules.rs): `two_managers_removed_at_the_same_time_never_leave_a_campus_unmanaged` |
| UC-003 checkPermission | A1 | A permission nobody declares | [access](../../crates/access/tests/integration/rules.rs): `undeclared_and_retired_permissions_fail` |
| UC-004 defineRole | A1 | Somebody changed the role meanwhile | [access](../../crates/access/tests/integration/rules/roles.rs): `a_role_changes_only_from_the_version_someone_read_and_all_at_once`<br>[access](../../crates/access/tests/integration/rules/roles.rs): `a_reset_applies_only_the_differences_someone_saw` |
| UC-004 defineRole | A2, A3 | Somebody holds it, or something uses it | [access](../../crates/access/tests/integration/rules/roles.rs): `a_role_is_deleted_once_nobody_holds_it`<br>[server](../../crates/server/tests/integration/completion.rs): `a_role_that_approves_a_course_or_enrols_in_it_is_not_deleted` |
| UC-005 viewAsRole | A1 | Viewing as another role only reads | [access](../../crates/access/tests/integration/rules.rs): `view_as_is_read_only_scoped_and_ends`<br>[server](../../crates/server/tests/integration/viewing.rs): `no_route_changes_anything_for_whoever_sees_as_another_role` |
| UC-005 viewAsRole | A2, A3 | It ends on leaving the scope, after an hour and on signing out | [access](../../crates/access/tests/integration/rules.rs): `view_as_is_read_only_scoped_and_ends`<br>[server](../../crates/server/tests/integration/viewing.rs): `signing_out_ends_what_the_browser_sees_as_another_role` |
| UC-005 viewAsRole | A4 | From the row of a participant | [view-as](../../web/tests/e2e/view-as.spec.ts): from a participant the course is seen with their role and none of their data, and it ends on going somewhere else |
| UC-006 signUp | A1 | The email has an account already | [identity](../../crates/identity/tests/integration/rules.rs): `answers_never_reveal_accounts_and_sign_in_is_throttled` |
| UC-006 signUp | A2 | The link expired or was used | [identity](../../crates/identity/tests/integration/rules.rs): `one_time_tokens_are_hashed_expire_and_work_once` |
| UC-006 signUp | rules | The domains of the campus and its terms | [identity](../../crates/identity/tests/integration/rules.rs): `whoever_signs_up_uses_an_address_the_campus_takes_and_accepts_its_terms` |
| UC-007 signIn | A1 | An identity not linked yet, and the last way in | [identity](../../crates/identity/tests/integration/rules.rs): `a_verified_email_links_by_policy_and_then_by_subject`<br>[identity](../../crates/identity/tests/integration/rules.rs): `an_unverified_or_unknown_email_never_links`<br>[identity](../../crates/identity/tests/integration/rules.rs): `an_account_without_a_password_keeps_its_last_way_in` |
| UC-007 signIn | A2, A3 | Recovery, and too many attempts | [identity](../../crates/identity/tests/integration/rules.rs): `recovery_checks_the_second_factor_first_and_never_signs_in`<br>[identity](../../crates/identity/tests/integration/rules.rs): `guesses_sent_at_once_count_one_by_one` |
| UC-008 setUpSecondFactor | A1 | The factor a role asks for; names and recovery codes | [identity](../../crates/identity/tests/integration/rules.rs): `a_role_can_require_a_second_factor`<br>[identity](../../crates/identity/tests/integration/rules.rs): `second_factors_have_a_name_each_and_recovery_codes_need_one` |
| UC-009 manageAccountLifecycle | A1 | A file of many rows | [server](../../crates/server/tests/integration/accounts.rs): `the_accounts_of_a_campus_are_listed_found_and_changed_in_bulk` |
| UC-009 manageAccountLifecycle | A2 | The grace period, scheduled once and cancelled once | [identity](../../crates/identity/tests/integration/rules.rs): `deletion_waits_for_the_grace_period_and_can_be_cancelled`<br>[identity](../../crates/identity/tests/integration/rules.rs): `a_deletion_is_scheduled_once_and_cancelled_once` |
| UC-009 manageAccountLifecycle | A3 | The second factors somebody lost are taken away | [identity](../../crates/identity/tests/integration/rules.rs): `a_manager_takes_the_second_factors_of_a_person_away`<br>[identity](../../crates/identity/tests/integration/rules.rs): `nobody_takes_the_second_factors_of_someone_who_holds_more_or_without_a_recent_sign_in` |
| UC-010 editProfile | A1 | Changed meanwhile by somebody else | [users](../../crates/users/tests/integration/rules.rs): `everyone_edits_their_own_profile_with_if_match` |
| UC-010 editProfile | A2 | A new email | [identity](../../crates/identity/tests/integration/rules.rs): `a_new_email_is_used_only_once_its_link_is_opened`<br>[identity](../../crates/identity/tests/integration/rules.rs): `the_new_email_is_another_one` |
| UC-011 manageCategories | A1, A2 | A category with content, or moved into itself | [courses](../../crates/courses/tests/integration/rules.rs): `a_category_is_deleted_only_when_empty`<br>[courses](../../crates/courses/tests/integration/rules.rs): `categories_form_a_tree_in_their_own_order_with_codes_unique_in_the_campus` |
| UC-012 createCourse | A1, A2 | The short name is taken; an archived course | [courses](../../crates/courses/tests/integration/rules.rs): `a_new_course_is_a_draft_with_a_first_section_and_its_creator_owns_and_teaches_it`<br>[courses](../../crates/courses/tests/integration/rules.rs): `a_course_goes_through_its_lifecycle_and_an_archived_one_is_read_only` |
| UC-013 organiseSections | A1 | A section deleted with its content comes back with it | [courses](../../crates/courses/tests/integration/rules.rs): `sections_nest_move_with_their_subtree_and_come_back_from_deletion` |
| UC-013 organiseSections | A2 | Two people reorder at once; sections stay in their course | [courses](../../crates/courses/tests/integration/rules.rs): `of_two_people_who_reorder_at_once_the_second_is_asked_to_look_again`<br>[courses](../../crates/courses/tests/integration/rules.rs): `sections_and_groups_stay_within_their_course` |
| UC-014 manageGroups | A1 | A membership another part of the campus gave | [courses](../../crates/courses/tests/integration/rules.rs): `groups_have_unique_names_and_each_origin_removes_only_its_memberships` |
| UC-014 manageGroups | A2 | A hidden group separates nobody | [courses](../../crates/courses/tests/integration/rules.rs): `only_a_group_its_members_see_each_other_in_separates_the_people_of_a_course` |
| UC-015 chooseCourseLayout | main | The presentation comes from the nearest scope and keeps the content | [courses](../../crates/courses/tests/integration/rules.rs): `a_course_takes_the_presentation_set_nearest_to_it_and_the_standard_one_without_any` |
| UC-016 enrolPeople | A1, A2 | Enrolled already; the people of a group | [enrol](../../crates/enrol/tests/integration/rules.rs): `a_manual_enrolment_gives_its_role_and_removing_it_takes_only_its_own`<br>[enrol](../../crates/enrol/tests/integration/rules.rs): `a_system_group_instance_follows_its_group` |
| UC-016 enrolPeople | rules | A period that ends before it starts, somebody of no campus | [enrol](../../crates/enrol/tests/integration/rules.rs): `an_enrolment_ends_after_it_starts_and_is_for_people_of_the_campus` |
| UC-017 selfEnrol | A1 | Approval | [enrol](../../crates/enrol/tests/integration/rules.rs): `an_instance_with_approval_waits_for_a_decision` |
| UC-017 selfEnrol | A3 | Full, closed, not open yet or turned off | [enrol](../../crates/enrol/tests/integration/rules.rs): `a_way_in_takes_nobody_before_it_opens_after_it_closes_or_while_it_is_off` |
| UC-017 selfEnrol | rules | Each method takes only what it has | [enrol](../../crates/enrol/tests/integration/rules.rs): `a_way_in_takes_only_what_its_method_has` |
| UC-018 manageEnrolment | A1 | The enrolment comes from a group | [enrol](../../crates/enrol/tests/integration/rules.rs): `a_system_group_instance_follows_its_group` |
| UC-020 expireEnrolments | A1 | Kept without the role | [enrol](../../crates/enrol/tests/integration/rules.rs): `an_ended_enrolment_follows_its_expiry_rule_once`<br>[enrol](../../crates/enrol/tests/integration/together.rs): `who_ended_without_the_role_does_not_get_it_back_with_the_others` |
| UC-021 addActivity | A1 | Settings the type refuses; a type turned off | [activities](../../crates/activities/tests/integration/exceptions.rs): `a_type_turned_off_adds_nothing_new_and_what_there_was_stays` |
| UC-022 restrictAccess | A1, A2 | What a condition depends on is gone | [activities](../../crates/activities/tests/integration/rules.rs): `a_condition_that_lost_its_group_opens_nothing_even_where_it_is_denied` |
| UC-023 grantException | A1, A3, A4 | Replaced, not needed, or wrong | [activities](../../crates/activities/tests/integration/exceptions.rs): `exceptions_are_replaced_validated_and_limited_to_types_that_support_them`<br>[activities](../../crates/activities/tests/integration/exceptions.rs): `a_course_module_without_dates_or_limits_takes_no_exceptions_and_one_never_adds_a_limit`<br>[activities](../../crates/activities/tests/integration/exceptions.rs): `an_exception_says_everything_that_is_wrong_with_it` |
| UC-025 deleteActivity | A1 | It could not be removed | [activities](../../crates/activities/tests/integration/rules.rs): `a_course_module_that_could_not_be_removed_says_why_and_is_tried_again` |
| UC-026 receiveGrade | A1 | The same grade twice | [records](../../crates/records/tests/integration/grades.rs): `the_same_grade_twice_changes_nothing_and_every_change_leaves_an_entry` |
| UC-027 configureRecords | A1 | A formula that reads itself, or on the grade of an activity | [records](../../crates/records/tests/integration/formulas.rs): `cycles_unknown_records_and_wrong_expressions_are_refused`<br>[records](../../crates/records/tests/integration/formulas.rs): `the_record_of_an_activity_is_graded_by_it_and_takes_no_formula` |
| UC-030 trackActivityProgress | rules | Progress stays when the person leaves | [progress](../../crates/progress/tests/integration/course.rs): `the_progress_of_a_person_stays_when_they_leave_the_course` |
| UC-031 configureCourseProgress | rules | Criteria and required courses that fit | [progress](../../crates/progress/tests/integration/course.rs): `a_criterion_is_of_what_the_course_has_and_within_its_range`<br>[progress](../../crates/progress/tests/integration/course.rs): `a_course_requires_other_courses_that_exist_and_never_itself` |
| UC-032 setProgressException | rules | A decision needs a reason | [progress](../../crates/progress/tests/integration/course.rs): `what_a_teacher_decides_needs_a_reason` |
| UC-033 uploadFile | A1, A2, A3 | No room, a type not taken, malware | [files](../../crates/files/tests/integration/rules.rs): `quotas_refuse_what_does_not_fit_and_count_only_attached_files`<br>[files](../../crates/files/tests/integration/rules.rs): `an_upload_keeps_to_its_area_and_the_content_decides_the_type`<br>[files](../../crates/files/tests/integration/rules.rs): `infected_content_is_never_kept_and_clean_content_is_marked_clean` |
| UC-033 uploadFile | rules | An upload out of time, a file with two owners | [files](../../crates/files/tests/integration/uploads.rs): `an_upload_past_its_hour_takes_nothing_and_a_file_has_one_owner` |
| UC-034 downloadFile | A1, A2, A3 | Not hers to read, a link out of time, a conversion | [files](../../crates/files/tests/integration/rules.rs): `content_is_stored_once_and_read_by_its_uploader_until_it_is_attached`<br>[files](../../crates/files/tests/integration/rules.rs): `a_signed_link_reads_one_file_until_it_expires`<br>[files](../../crates/files/tests/integration/rules.rs): `a_thumbnail_is_made_once_by_a_job_and_read_through_its_own_link` |
| UC-035 retryDeliveries | A1 | The listener is turned off | [events](../../crates/events/tests/integration/rules.rs): `the_deliveries_of_a_listener_turned_off_wait_and_are_not_lost` |
| UC-035 retryDeliveries | A2 | It is no longer failed | [server](../../crates/server/tests/integration/operations.rs): `the_reactions_that_failed_are_listed_and_done_again` |
| UC-036 reviewAuditLog | main | Read by scope and by who did it | [events](../../crates/events/tests/integration/rules.rs): `the_audit_log_is_read_by_scope_and_by_actor_newest_first` |
| UC-036 reviewAuditLog | A1 | Only where the reader may see it | [server](../../crates/server/tests/integration/operations.rs): `the_audit_log_is_read_where_someone_may_see_it_with_filters` |
| UC-036 reviewAuditLog | A2 | Somebody erased | [server](../../crates/server/tests/integration/erasure.rs): `nothing_names_a_person_once_erased_and_purged_but_their_tombstone_and_the_audit_log` |
| UC-037 setNotificationPreferences | A1, A2 | A type that cannot be turned off, or is locked | [notify](../../crates/notify/tests/integration/inbox.rs): `a_person_turns_types_off_except_the_required_ones`<br>[notify](../../crates/notify/tests/integration/channels.rs): `a_locked_default_of_the_campus_wins_over_the_person` |
| UC-037 setNotificationPreferences | rules | Templates and defaults of the campus | [notify](../../crates/notify/tests/integration/channels.rs): `a_template_and_a_default_are_of_a_type_and_a_channel_there_are` |
| UC-038 sendMessage | A1, A2 | Blocked, without saying who; deleted by everyone | [notify](../../crates/notify/tests/integration/conversations.rs): `a_block_or_the_rule_of_the_campus_stops_writing`<br>[notify](../../crates/notify/tests/integration/conversations.rs): `a_group_conversation_gathers_people_and_a_message_everyone_deleted_is_purged` |
| UC-039 viewCalendar | A1 | The dates of what the person does not see | [calendar](../../crates/calendar/tests/integration/entries.rs): `a_course_does_not_tell_the_dates_of_what_its_conditions_keep_from_a_person` |
| UC-039 viewCalendar | rules | An entry with dates that do not fit | [calendar](../../crates/calendar/tests/integration/entries.rs): `an_entry_ends_after_it_starts_and_a_whole_day_goes_from_midnight_to_midnight` |
| UC-040 subscribeCalendar | A1 | The other calendar does not answer, or is inside the network | [calendar](../../crates/calendar/tests/integration/feeds.rs): `a_calendar_that_does_not_answer_says_why_and_its_events_stay`<br>[calendar](../../crates/calendar/tests/integration/feeds.rs): `a_calendar_of_the_network_of_the_server_is_not_read` |
| UC-040 subscribeCalendar | A2 | The address is revoked | [calendar](../../crates/calendar/tests/integration/feeds.rs): `a_feed_gives_what_its_owner_sees_until_it_is_revoked` |
| UC-041 changeSetting | A1, A2 | Locked above, or a value that does not fit | [settings](../../crates/settings/tests/integration/rules.rs): `a_locked_value_holds_for_every_scope_below`<br>[settings](../../crates/settings/tests/integration/rules.rs): `values_keep_to_their_kind_their_levels_and_their_permission` |
| UC-041 changeSetting | A3 | It applies at the next start | [settings](../../crates/settings/tests/integration/rules.rs): `a_setting_read_when_a_process_starts_is_kept_at_once_and_says_it_waits` |
| UC-042 monitorTasks | A1, A2 | One at a time by key; a worker that stops | [tasks](../../crates/tasks/tests/integration/rules.rs): `jobs_sharing_a_concurrency_key_run_one_at_a_time`<br>[tasks](../../crates/tasks/tests/integration/rules.rs): `the_job_of_a_stopped_worker_is_taken_again_when_its_lease_expires` |
| UC-042 monitorTasks | A3, A4 | The job or the schedule is no longer as it was shown, or the rule is wrong | [server](../../crates/server/tests/integration/operations.rs): `the_background_work_is_followed_repeated_and_stopped`<br>[server](../../crates/server/tests/integration/operations.rs): `what_repeats_is_changed_by_whoever_read_it_as_it_is_and_done_at_once` |
| UC-043 exportMyData | A1, A2 | A part fails; the package expired | [privacy](../../crates/privacy/tests/integration/exports.rs): `an_export_waits_for_the_part_that_failed_and_asks_only_for_it_again`<br>[privacy](../../crates/privacy/tests/integration/exports.rs): `an_exported_package_is_forgotten_when_its_time_ends` |
| UC-044 processDeletionRequest | A1, A2, A3 | Held, rejected, and what is kept for a time | [privacy](../../crates/privacy/tests/integration/deletions.rs): `a_legal_hold_keeps_the_deletion_waiting_until_it_is_released`<br>[privacy](../../crates/privacy/tests/integration/deletions.rs): `a_rejected_deletion_changes_nothing`<br>[privacy](../../crates/privacy/tests/integration/retention.rs): `what_an_erasure_keeps_is_purged_when_its_retention_ends`<br>[privacy](../../crates/privacy/tests/integration/retention.rs): `what_a_campus_keeps_is_kept_at_least_a_day` |
| UC-047 registerApiClient | rules | A token for an account that is not active, or that asks for nothing | [identity](../../crates/identity/tests/integration/rules.rs): `a_token_is_for_an_active_account_and_says_what_is_missing` |
| UC-052 renameTerms | A1 | Locked above | [customise](../../crates/customise/tests/integration/resolution.rs): `a_lock_above_keeps_its_word_and_refuses_renames_below` |
| UC-052 renameTerms | rules | The words around agree with the gender said, or with that of the word it stands for | [customise](../../crates/customise/tests/integration/resolution.rs): `a_renamed_word_has_the_gender_said_or_that_of_the_word_it_stands_for`<br>[web](../../web/tests/unit/translator.test.ts) |
| UC-053 defineCustomField | rules | A kind and choices there are | [customise](../../crates/customise/tests/integration/resolution.rs): `a_field_is_of_a_kind_there_is_and_offers_each_choice_once` |
| UC-054 arrangeLayout | A1 | A widget that is no longer there | [customise](../../crates/customise/tests/integration/pages.rs): `a_locked_layout_holds_below_and_a_widget_no_longer_declared_is_skipped` |
| UC-055 editTheme | A1 | No seed gives a pair without contrast | [customise](../../crates/customise/tests/integration/schemes.rs): `every_seed_grows_schemes_that_keep_their_contrast` |
| UC-056 createRule | A1, A2 | An action fails; a rule that would call itself | [customise](../../crates/customise/tests/integration/rules.rs): `a_failing_action_is_recorded_and_published_and_the_actions_before_it_stay_done`<br>[customise](../../crates/customise/tests/integration/rules.rs): `a_rule_keeps_to_its_trigger_and_to_the_actions_modules_declare`<br>[customise](../../crates/customise/tests/integration/rules.rs): `a_rule_runs_once_per_event_below_its_scope_when_its_conditions_hold` |
| UC-056 createRule | rules | Conditions within bounds | [customise](../../crates/customise/tests/integration/rules.rs): `the_conditions_of_a_rule_are_bounded_and_say_where_they_are_wrong` |
| UC-057 switchFeature | A1 | Locked above | [customise](../../crates/customise/tests/integration/resolution.rs): `a_flag_resolves_down_to_sections_and_guards_what_it_offers` |
| UC-058 shareCustomisation | A1 | What the site does not have is left out | [customise](../../crates/customise/tests/integration/packages.rs): `what_needs_something_not_installed_is_left_out_and_the_rest_is_imported` |
| UC-058 shareCustomisation | A2 | What the scope cannot take, or is locked above | [customise](../../crates/customise/tests/integration/packages.rs): `an_import_that_does_not_fit_the_scope_is_refused_whole` |

## Where this version differs from the use case

| Flow | What this version does |
| --- | --- |
| UC-014 A2 | The check of a hidden group is there and tested; no operation chooses a group for the mode of a course yet |
| UC-015 A1 | The client shows the standard presentation when the one chosen is not installed; the teacher is not told |
| UC-017 A2 | No payment: it comes with the plugins of the way in, in the phase after this one |
| UC-019 | A course does not take the people of another: the ways in by hand, by a system group and by the person cover this version |
| UC-036 | The log is read and filtered; it is not taken away in a file |
| UC-047 A1, A2, A3 | No limit by token, no refresh tokens and no notice of routes to be retired: they come with the applications that act for a person |
| UC-053 A1 | The type of a field is never changed: another field is created |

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
- An export of grades is not deleted by hand: it goes when it expires, seven days later.
- The end-to-end tests need a running Kampus with a mailbox and are run before a release, not in continuous integration.
