---
id: REQ
status: draft
origin: requirements
sourceOfTruth: model
---

# Requirements

## Index

- [Actors](./actors.md)
- [Requirements catalogue](./requirements.md)

## Use cases

| ID | Use case | Actor | Package | Requirement | Analysis | Design | Implementation | Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| UC-001 | [Grant a role in a scope](./use-cases/grantRole/README.md) | Manager, Teacher | access | RF-020 | [card](../02-analysis/use-cases/grantRole/README.md) | [card](../03-design/use-cases/grantRole/README.md) | [card](../04-implementation/use-cases/grantRole/README.md) | accepted |
| UC-002 | [Override permissions in a scope](./use-cases/overridePermission/README.md) | Manager, Teacher | access | RF-024 | [card](../02-analysis/use-cases/overridePermission/README.md) | [card](../03-design/use-cases/overridePermission/README.md) | [card](../04-implementation/use-cases/overridePermission/README.md) | accepted |
| UC-003 | [Check a permission, with its explanation](./use-cases/checkPermission/README.md) | System | access | RF-022 | [card](../02-analysis/use-cases/checkPermission/README.md) | [card](../03-design/use-cases/checkPermission/README.md) | [card](../04-implementation/use-cases/checkPermission/README.md) | accepted |
| UC-004 | [Define a role from a template](./use-cases/defineRole/README.md) | Campus administrator | access | RF-021 | [card](../02-analysis/use-cases/defineRole/README.md) | [card](../03-design/use-cases/defineRole/README.md) | [card](../04-implementation/use-cases/defineRole/README.md) | accepted |
| UC-005 | [View a scope as another role](./use-cases/viewAsRole/README.md) | Teacher, Manager | access | RF-023 | [card](../02-analysis/use-cases/viewAsRole/README.md) | [card](../03-design/use-cases/viewAsRole/README.md) | [card](../04-implementation/use-cases/viewAsRole/README.md) | accepted |
| UC-006 | [Sign up and confirm an account](./use-cases/signUp/README.md) | Visitor | identity | RF-010 | [card](../02-analysis/use-cases/signUp/README.md) | [card](../03-design/use-cases/signUp/README.md) | [card](../04-implementation/use-cases/signUp/README.md) | accepted |
| UC-007 | [Sign in, or recover access](./use-cases/signIn/README.md) | Visitor | identity | RF-011 | [card](../02-analysis/use-cases/signIn/README.md) | [card](../03-design/use-cases/signIn/README.md) | [card](../04-implementation/use-cases/signIn/README.md) | accepted |
| UC-008 | [Set up a second factor](./use-cases/setUpSecondFactor/README.md) | Authenticated user | identity | RF-012 | [card](../02-analysis/use-cases/setUpSecondFactor/README.md) | [card](../03-design/use-cases/setUpSecondFactor/README.md) | [card](../04-implementation/use-cases/setUpSecondFactor/README.md) | accepted |
| UC-009 | [Manage the lifecycle of accounts](./use-cases/manageAccountLifecycle/README.md) | Manager | identity | RF-013 | [card](../02-analysis/use-cases/manageAccountLifecycle/README.md) | [card](../03-design/use-cases/manageAccountLifecycle/README.md) | [card](../04-implementation/use-cases/manageAccountLifecycle/README.md) | accepted |
| UC-010 | [Edit a profile](./use-cases/editProfile/README.md) | Authenticated user, Manager | users | RF-014 | [card](../02-analysis/use-cases/editProfile/README.md) | [card](../03-design/use-cases/editProfile/README.md) | [card](../04-implementation/use-cases/editProfile/README.md) | accepted |
| UC-011 | [Manage course categories](./use-cases/manageCategories/README.md) | Manager | courses | RF-030 | [card](../02-analysis/use-cases/manageCategories/README.md) | [card](../03-design/use-cases/manageCategories/README.md) | [card](../04-implementation/use-cases/manageCategories/README.md) | accepted |
| UC-012 | [Create and configure a course](./use-cases/createCourse/README.md) | Course creator, Manager | courses | RF-031 | [card](../02-analysis/use-cases/createCourse/README.md) | [card](../03-design/use-cases/createCourse/README.md) | [card](../04-implementation/use-cases/createCourse/README.md) | accepted |
| UC-013 | [Organise the sections of a course](./use-cases/organiseSections/README.md) | Teacher | courses | RF-032 | [card](../02-analysis/use-cases/organiseSections/README.md) | [card](../03-design/use-cases/organiseSections/README.md) | [card](../04-implementation/use-cases/organiseSections/README.md) | accepted |
| UC-014 | [Manage groups and group sets](./use-cases/manageGroups/README.md) | Teacher | courses | RF-033 | [card](../02-analysis/use-cases/manageGroups/README.md) | [card](../03-design/use-cases/manageGroups/README.md) | [card](../04-implementation/use-cases/manageGroups/README.md) | accepted |
| UC-015 | [Choose a course layout](./use-cases/chooseCourseLayout/README.md) | Teacher | courses | RF-034 | [card](../02-analysis/use-cases/chooseCourseLayout/README.md) | [card](../03-design/use-cases/chooseCourseLayout/README.md) | [card](../04-implementation/use-cases/chooseCourseLayout/README.md) | accepted |
| UC-016 | [Enrol people in a course](./use-cases/enrolPeople/README.md) | Teacher, Manager | enrolment | RF-040 | [card](../02-analysis/use-cases/enrolPeople/README.md) | [card](../03-design/use-cases/enrolPeople/README.md) | [card](../04-implementation/use-cases/enrolPeople/README.md) | accepted |
| UC-017 | [Enrol oneself in a course](./use-cases/selfEnrol/README.md) | Authenticated user | enrolment | RF-042 | [card](../02-analysis/use-cases/selfEnrol/README.md) | [card](../03-design/use-cases/selfEnrol/README.md) | [card](../04-implementation/use-cases/selfEnrol/README.md) | accepted |
| UC-018 | [Manage an enrolment](./use-cases/manageEnrolment/README.md) | Teacher, Manager | enrolment | RF-041 | [card](../02-analysis/use-cases/manageEnrolment/README.md) | [card](../03-design/use-cases/manageEnrolment/README.md) | [card](../04-implementation/use-cases/manageEnrolment/README.md) | accepted |
| UC-019 | [Link a system group or a course](./use-cases/linkEnrolmentSource/README.md) | Manager | enrolment | RF-040 | [card](../02-analysis/use-cases/linkEnrolmentSource/README.md) | [card](../03-design/use-cases/linkEnrolmentSource/README.md) | [card](../04-implementation/use-cases/linkEnrolmentSource/README.md) | accepted |
| UC-020 | [Expire enrolments](./use-cases/expireEnrolments/README.md) | System | enrolment | RF-041 | [card](../02-analysis/use-cases/expireEnrolments/README.md) | [card](../03-design/use-cases/expireEnrolments/README.md) | [card](../04-implementation/use-cases/expireEnrolments/README.md) | accepted |
| UC-021 | [Add an activity or material](./use-cases/addActivity/README.md) | Teacher | activities | RF-050 | [card](../02-analysis/use-cases/addActivity/README.md) | [card](../03-design/use-cases/addActivity/README.md) | [card](../04-implementation/use-cases/addActivity/README.md) | accepted |
| UC-022 | [Restrict access to an activity or section](./use-cases/restrictAccess/README.md) | Teacher | activities | RF-051 | [card](../02-analysis/use-cases/restrictAccess/README.md) | [card](../03-design/use-cases/restrictAccess/README.md) | [card](../04-implementation/use-cases/restrictAccess/README.md) | accepted |
| UC-023 | [Grant an exception](./use-cases/grantException/README.md) | Teacher | activities | RF-054 | [card](../02-analysis/use-cases/grantException/README.md) | [card](../03-design/use-cases/grantException/README.md) | [card](../04-implementation/use-cases/grantException/README.md) | accepted |
| UC-024 | [Copy or move an activity](./use-cases/copyActivity/README.md) | Teacher | activities | RF-053 | [card](../02-analysis/use-cases/copyActivity/README.md) | [card](../03-design/use-cases/copyActivity/README.md) | [card](../04-implementation/use-cases/copyActivity/README.md) | accepted |
| UC-025 | [Delete and restore an activity](./use-cases/deleteActivity/README.md) | Teacher | activities | RF-050 | [card](../02-analysis/use-cases/deleteActivity/README.md) | [card](../03-design/use-cases/deleteActivity/README.md) | [card](../04-implementation/use-cases/deleteActivity/README.md) | accepted |
| UC-026 | [Receive a grade from an activity](./use-cases/receiveGrade/README.md) | System | records | RF-061 | [card](../02-analysis/use-cases/receiveGrade/README.md) | [card](../03-design/use-cases/receiveGrade/README.md) | [card](../04-implementation/use-cases/receiveGrade/README.md) | accepted |
| UC-027 | [Configure the academic records of a course](./use-cases/configureRecords/README.md) | Teacher | records | RF-060 | [card](../02-analysis/use-cases/configureRecords/README.md) | [card](../03-design/use-cases/configureRecords/README.md) | [card](../04-implementation/use-cases/configureRecords/README.md) | accepted |
| UC-028 | [Override or lock a grade](./use-cases/overrideGrade/README.md) | Teacher | records | RF-061 | [card](../02-analysis/use-cases/overrideGrade/README.md) | [card](../03-design/use-cases/overrideGrade/README.md) | [card](../04-implementation/use-cases/overrideGrade/README.md) | accepted |
| UC-029 | [See grades](./use-cases/viewGrades/README.md) | Student, Teacher | records | RF-062 | [card](../02-analysis/use-cases/viewGrades/README.md) | [card](../03-design/use-cases/viewGrades/README.md) | [card](../04-implementation/use-cases/viewGrades/README.md) | accepted |
| UC-030 | [Track activity progress](./use-cases/trackActivityProgress/README.md) | System | progress | RF-063 | [card](../02-analysis/use-cases/trackActivityProgress/README.md) | [card](../03-design/use-cases/trackActivityProgress/README.md) | [card](../04-implementation/use-cases/trackActivityProgress/README.md) | accepted |
| UC-031 | [Configure course progress](./use-cases/configureCourseProgress/README.md) | Teacher | progress | RF-063 | [card](../02-analysis/use-cases/configureCourseProgress/README.md) | [card](../03-design/use-cases/configureCourseProgress/README.md) | [card](../04-implementation/use-cases/configureCourseProgress/README.md) | accepted |
| UC-032 | [Set a progress exception](./use-cases/setProgressException/README.md) | Teacher | progress | RF-063 | [card](../02-analysis/use-cases/setProgressException/README.md) | [card](../03-design/use-cases/setProgressException/README.md) | [card](../04-implementation/use-cases/setProgressException/README.md) | accepted |
| UC-033 | [Upload a file](./use-cases/uploadFile/README.md) | Authenticated user | files | RF-080 | [card](../02-analysis/use-cases/uploadFile/README.md) | [card](../03-design/use-cases/uploadFile/README.md) | [card](../04-implementation/use-cases/uploadFile/README.md) | accepted |
| UC-034 | [Open or download a file](./use-cases/downloadFile/README.md) | Authenticated user | files | RF-080 | [card](../02-analysis/use-cases/downloadFile/README.md) | [card](../03-design/use-cases/downloadFile/README.md) | [card](../04-implementation/use-cases/downloadFile/README.md) | accepted |
| UC-035 | [Review and retry failed event deliveries](./use-cases/retryDeliveries/README.md) | Campus administrator | events | RF-081 | [card](../02-analysis/use-cases/retryDeliveries/README.md) | [card](../03-design/use-cases/retryDeliveries/README.md) | [card](../04-implementation/use-cases/retryDeliveries/README.md) | accepted |
| UC-036 | [Review the audit log](./use-cases/reviewAuditLog/README.md) | Teacher, Manager | events | RF-082 | [card](../02-analysis/use-cases/reviewAuditLog/README.md) | [card](../03-design/use-cases/reviewAuditLog/README.md) | [card](../04-implementation/use-cases/reviewAuditLog/README.md) | accepted |
| UC-037 | [Choose how to be notified](./use-cases/setNotificationPreferences/README.md) | Authenticated user | notify | RF-070 | [card](../02-analysis/use-cases/setNotificationPreferences/README.md) | [card](../03-design/use-cases/setNotificationPreferences/README.md) | [card](../04-implementation/use-cases/setNotificationPreferences/README.md) | accepted |
| UC-038 | [Send a message](./use-cases/sendMessage/README.md) | Authenticated user | notify | RF-071 | [card](../02-analysis/use-cases/sendMessage/README.md) | [card](../03-design/use-cases/sendMessage/README.md) | [card](../04-implementation/use-cases/sendMessage/README.md) | accepted |
| UC-039 | [See the calendar](./use-cases/viewCalendar/README.md) | Authenticated user | calendar | RF-072 | [card](../02-analysis/use-cases/viewCalendar/README.md) | [card](../03-design/use-cases/viewCalendar/README.md) | [card](../04-implementation/use-cases/viewCalendar/README.md) | accepted |
| UC-040 | [Subscribe to or export a calendar](./use-cases/subscribeCalendar/README.md) | Authenticated user | calendar | RF-072 | [card](../02-analysis/use-cases/subscribeCalendar/README.md) | [card](../03-design/use-cases/subscribeCalendar/README.md) | [card](../04-implementation/use-cases/subscribeCalendar/README.md) | accepted |
| UC-041 | [Change a setting](./use-cases/changeSetting/README.md) | Campus administrator, Manager, Teacher | settings | RF-090 | [card](../02-analysis/use-cases/changeSetting/README.md) | [card](../03-design/use-cases/changeSetting/README.md) | [card](../04-implementation/use-cases/changeSetting/README.md) | accepted |
| UC-042 | [Monitor background tasks](./use-cases/monitorTasks/README.md) | Campus administrator | tasks | RF-092 | [card](../02-analysis/use-cases/monitorTasks/README.md) | [card](../03-design/use-cases/monitorTasks/README.md) | [card](../04-implementation/use-cases/monitorTasks/README.md) | accepted |
| UC-043 | [Export my personal data](./use-cases/exportMyData/README.md) | Authenticated user | privacy | RF-093 | [card](../02-analysis/use-cases/exportMyData/README.md) | [card](../03-design/use-cases/exportMyData/README.md) | [card](../04-implementation/use-cases/exportMyData/README.md) | accepted |
| UC-044 | [Process a deletion request](./use-cases/processDeletionRequest/README.md) | Campus administrator | privacy | RF-093 | [card](../02-analysis/use-cases/processDeletionRequest/README.md) | [card](../03-design/use-cases/processDeletionRequest/README.md) | [card](../04-implementation/use-cases/processDeletionRequest/README.md) | accepted |
| UC-045 | [Choose a language](./use-cases/chooseLanguage/README.md) | Authenticated user | i18n | RF-091 | [card](../02-analysis/use-cases/chooseLanguage/README.md) | [card](../03-design/use-cases/chooseLanguage/README.md) | [card](../04-implementation/use-cases/chooseLanguage/README.md) | accepted |
| UC-046 | [Install language packs and customise messages](./use-cases/manageLanguagePacks/README.md) | Campus administrator | i18n | RF-091 | [card](../02-analysis/use-cases/manageLanguagePacks/README.md) | [card](../03-design/use-cases/manageLanguagePacks/README.md) | [card](../04-implementation/use-cases/manageLanguagePacks/README.md) | accepted |
| UC-047 | [Register an API client](./use-cases/registerApiClient/README.md) | Integrator, Campus administrator | api | RF-103 | [card](../02-analysis/use-cases/registerApiClient/README.md) | [card](../03-design/use-cases/registerApiClient/README.md) | [card](../04-implementation/use-cases/registerApiClient/README.md) | accepted |
| UC-048 | [Subscribe a webhook](./use-cases/subscribeWebhook/README.md) | Integrator | api | RF-104 | [card](../02-analysis/use-cases/subscribeWebhook/README.md) | [card](../03-design/use-cases/subscribeWebhook/README.md) | [card](../04-implementation/use-cases/subscribeWebhook/README.md) | accepted |
| UC-049 | [Install a plugin](./use-cases/installPlugin/README.md) | Campus administrator | plugins | RF-100 | [card](../02-analysis/use-cases/installPlugin/README.md) | [card](../03-design/use-cases/installPlugin/README.md) | [card](../04-implementation/use-cases/installPlugin/README.md) | accepted |
| UC-050 | [Upgrade, disable or remove a plugin](./use-cases/managePlugin/README.md) | Campus administrator | plugins | RF-100 | [card](../02-analysis/use-cases/managePlugin/README.md) | [card](../03-design/use-cases/managePlugin/README.md) | [card](../04-implementation/use-cases/managePlugin/README.md) | accepted |
| UC-051 | [Build and package a plugin](./use-cases/buildPlugin/README.md) | Plugin developer | plugins | RF-102 | [card](../02-analysis/use-cases/buildPlugin/README.md) | [card](../03-design/use-cases/buildPlugin/README.md) | [card](../04-implementation/use-cases/buildPlugin/README.md) | accepted |
| UC-052 | [Rename terms](./use-cases/renameTerms/README.md) | Campus administrator, Manager | customise | RF-006 | [card](../02-analysis/use-cases/renameTerms/README.md) | [card](../03-design/use-cases/renameTerms/README.md) | [card](../04-implementation/use-cases/renameTerms/README.md) | accepted |
| UC-053 | [Define a custom field](./use-cases/defineCustomField/README.md) | Campus administrator, Manager | customise | RF-006 | [card](../02-analysis/use-cases/defineCustomField/README.md) | [card](../03-design/use-cases/defineCustomField/README.md) | [card](../04-implementation/use-cases/defineCustomField/README.md) | accepted |
| UC-054 | [Arrange a page and its menus](./use-cases/arrangeLayout/README.md) | Campus administrator, Teacher | customise | RF-006 | [card](../02-analysis/use-cases/arrangeLayout/README.md) | [card](../03-design/use-cases/arrangeLayout/README.md) | [card](../04-implementation/use-cases/arrangeLayout/README.md) | accepted |
| UC-055 | [Edit the theme](./use-cases/editTheme/README.md) | Campus administrator | customise | RF-115 | [card](../02-analysis/use-cases/editTheme/README.md) | [card](../03-design/use-cases/editTheme/README.md) | [card](../04-implementation/use-cases/editTheme/README.md) | accepted |
| UC-056 | [Create a rule](./use-cases/createRule/README.md) | Campus administrator, Teacher | customise | RF-006 | [card](../02-analysis/use-cases/createRule/README.md) | [card](../03-design/use-cases/createRule/README.md) | [card](../04-implementation/use-cases/createRule/README.md) | accepted |
| UC-057 | [Switch a feature or module on or off](./use-cases/switchFeature/README.md) | Campus administrator, Manager | customise | RF-118 | [card](../02-analysis/use-cases/switchFeature/README.md) | [card](../03-design/use-cases/switchFeature/README.md) | [card](../04-implementation/use-cases/switchFeature/README.md) | accepted |
| UC-058 | [Export and import customisations](./use-cases/shareCustomisation/README.md) | Campus administrator | customise | RF-004 | [card](../02-analysis/use-cases/shareCustomisation/README.md) | [card](../03-design/use-cases/shareCustomisation/README.md) | [card](../04-implementation/use-cases/shareCustomisation/README.md) | accepted |
| UC-059 | [Open help for the current screen](./use-cases/openHelp/README.md) | Authenticated user | help | RF-009 | [card](../02-analysis/use-cases/openHelp/README.md) | [card](../03-design/use-cases/openHelp/README.md) | [card](../04-implementation/use-cases/openHelp/README.md) | accepted |
| UC-060 | [Take a guided tour or follow the onboarding checklist](./use-cases/takeGuidedTour/README.md) | Authenticated user | help | RF-009 | [card](../02-analysis/use-cases/takeGuidedTour/README.md) | [card](../03-design/use-cases/takeGuidedTour/README.md) | [card](../04-implementation/use-cases/takeGuidedTour/README.md) | accepted |
| UC-061 | [Start an activity again](./use-cases/resetActivity/README.md) | Teacher | activities | RF-053 | [card](../02-analysis/use-cases/resetActivity/README.md) | [card](../03-design/use-cases/resetActivity/README.md) | [card](../04-implementation/use-cases/resetActivity/README.md) | accepted |
| UC-062 | [Keep the files of a folder](./use-cases/manageFolder/README.md) | Teacher | materials | RF-052 | [card](../02-analysis/use-cases/manageFolder/README.md) | [card](../03-design/use-cases/manageFolder/README.md) | [card](../04-implementation/use-cases/manageFolder/README.md) | accepted |
| UC-063 | [Read a folder, or take it whole](./use-cases/readFolder/README.md) | Student | materials | RF-052 | [card](../02-analysis/use-cases/readFolder/README.md) | [card](../03-design/use-cases/readFolder/README.md) | [card](../04-implementation/use-cases/readFolder/README.md) | accepted |
| UC-064 | [Open a link of a course](./use-cases/openLink/README.md) | Student | materials | RF-052 | [card](../02-analysis/use-cases/openLink/README.md) | [card](../03-design/use-cases/openLink/README.md) | [card](../04-implementation/use-cases/openLink/README.md) | accepted |
| UC-065 | [Choose the sites links may show inside a page](./use-cases/allowEmbeddedSites/README.md) | Campus administrator | materials | RF-052 | [card](../02-analysis/use-cases/allowEmbeddedSites/README.md) | [card](../03-design/use-cases/allowEmbeddedSites/README.md) | [card](../04-implementation/use-cases/allowEmbeddedSites/README.md) | accepted |
| UC-066 | [Convert a plugin of another platform](./use-cases/convertPlugin/README.md) | Plugin developer | plugins | RF-101 | [card](../02-analysis/use-cases/convertPlugin/README.md) | [card](../03-design/use-cases/convertPlugin/README.md) | [card](../04-implementation/use-cases/convertPlugin/README.md) | accepted |
| UC-067 | [Answer a choice](./use-cases/answerChoice/README.md) | Student | choice | RF-052 | [card](../02-analysis/use-cases/answerChoice/README.md) | [card](../03-design/use-cases/answerChoice/README.md) | [card](../04-implementation/use-cases/answerChoice/README.md) | accepted |
| UC-068 | [See who chose what](./use-cases/reviewChoice/README.md) | Teacher | choice | RF-052 | [card](../02-analysis/use-cases/reviewChoice/README.md) | [card](../03-design/use-cases/reviewChoice/README.md) | [card](../04-implementation/use-cases/reviewChoice/README.md) | accepted |
| UC-069 | [Answer a survey](./use-cases/answerSurvey/README.md) | Student | survey | RF-052 | [card](../02-analysis/use-cases/answerSurvey/README.md) | [card](../03-design/use-cases/answerSurvey/README.md) | [card](../04-implementation/use-cases/answerSurvey/README.md) | accepted |
| UC-070 | [Write the questions of a survey](./use-cases/writeSurvey/README.md) | Teacher | survey | RF-052 | [card](../02-analysis/use-cases/writeSurvey/README.md) | [card](../03-design/use-cases/writeSurvey/README.md) | [card](../04-implementation/use-cases/writeSurvey/README.md) | accepted |
| UC-071 | [Read the results of a survey](./use-cases/reviewSurvey/README.md) | Teacher | survey | RF-052 | [card](../02-analysis/use-cases/reviewSurvey/README.md) | [card](../03-design/use-cases/reviewSurvey/README.md) | [card](../04-implementation/use-cases/reviewSurvey/README.md) | accepted |
| UC-072 | [Read a forum](./use-cases/readForum/README.md) | Student | forum | RF-052 | [card](../02-analysis/use-cases/readForum/README.md) | [card](../03-design/use-cases/readForum/README.md) | [card](../04-implementation/use-cases/readForum/README.md) | accepted |
| UC-073 | [Start a discussion](./use-cases/startDiscussion/README.md) | Student | forum | RF-052 | [card](../02-analysis/use-cases/startDiscussion/README.md) | [card](../03-design/use-cases/startDiscussion/README.md) | [card](../04-implementation/use-cases/startDiscussion/README.md) | accepted |
| UC-074 | [Answer in a discussion](./use-cases/answerDiscussion/README.md) | Student | forum | RF-052 | [card](../02-analysis/use-cases/answerDiscussion/README.md) | [card](../03-design/use-cases/answerDiscussion/README.md) | [card](../04-implementation/use-cases/answerDiscussion/README.md) | accepted |
| UC-075 | [Keep a forum in order](./use-cases/keepForumInOrder/README.md) | Teacher | forum | RF-052 | [card](../02-analysis/use-cases/keepForumInOrder/README.md) | [card](../03-design/use-cases/keepForumInOrder/README.md) | [card](../04-implementation/use-cases/keepForumInOrder/README.md) | accepted |
| UC-080 | [Hand in an assignment](./use-cases/handInAssignment/README.md) | Student | assignment | RF-052 | [card](../02-analysis/use-cases/handInAssignment/README.md) | [card](../03-design/use-cases/handInAssignment/README.md) | [card](../04-implementation/use-cases/handInAssignment/README.md) | accepted |
| UC-081 | [Grade an assignment](./use-cases/gradeAssignment/README.md) | Teacher | assignment | RF-052 | [card](../02-analysis/use-cases/gradeAssignment/README.md) | [card](../03-design/use-cases/gradeAssignment/README.md) | [card](../04-implementation/use-cases/gradeAssignment/README.md) | accepted |
| UC-100 | [Read a report](./use-cases/readReport/README.md) | Teacher, Manager | reports | RF-082 | [card](../02-analysis/use-cases/readReport/README.md) | [card](../03-design/use-cases/readReport/README.md) | [card](../04-implementation/use-cases/readReport/README.md) | accepted |
| UC-101 | [Take a report to a file](./use-cases/exportReport/README.md) | Teacher, Manager | reports | RF-083 | [card](../02-analysis/use-cases/exportReport/README.md) | [card](../03-design/use-cases/exportReport/README.md) | [card](../04-implementation/use-cases/exportReport/README.md) | accepted |
| UC-102 | [Write to the people of a report](./use-cases/writeToReport/README.md) | Teacher, Manager | reports | RF-084 | [card](../02-analysis/use-cases/writeToReport/README.md) | [card](../03-design/use-cases/writeToReport/README.md) | [card](../04-implementation/use-cases/writeToReport/README.md) | accepted |
| UC-103 | [Send a report by email each week or month](./use-cases/scheduleReport/README.md) | Teacher, Manager | reports | RF-085 | [card](../02-analysis/use-cases/scheduleReport/README.md) | [card](../03-design/use-cases/scheduleReport/README.md) | [card](../04-implementation/use-cases/scheduleReport/README.md) | accepted |
| UC-104 | [See who is in the course now](./use-cases/seePeopleOnline/README.md) | Teacher | activities | RF-086 | [card](../02-analysis/use-cases/seePeopleOnline/README.md) | [card](../03-design/use-cases/seePeopleOnline/README.md) | [card](../04-implementation/use-cases/seePeopleOnline/README.md) | accepted |
| UC-105 | [See what is left to do](./use-cases/seeWhatIsLeft/README.md) | Student | progress | RF-087 | [card](../02-analysis/use-cases/seeWhatIsLeft/README.md) | [card](../03-design/use-cases/seeWhatIsLeft/README.md) | [card](../04-implementation/use-cases/seeWhatIsLeft/README.md) | accepted |
| UC-120 | [Write a question](./use-cases/writeQuestion/README.md) | Teacher, Manager | questions | RF-088 | [card](../02-analysis/use-cases/writeQuestion/README.md) | [card](../03-design/use-cases/writeQuestion/README.md) | [card](../04-implementation/use-cases/writeQuestion/README.md) | accepted |
| UC-121 | [Keep a question bank in order](./use-cases/arrangeQuestionBank/README.md) | Teacher, Manager | questions | RF-088 | [card](../02-analysis/use-cases/arrangeQuestionBank/README.md) | [card](../03-design/use-cases/arrangeQuestionBank/README.md) | [card](../04-implementation/use-cases/arrangeQuestionBank/README.md) | accepted |

### Use-case diagram

![Use cases](./use-case-overview.svg)

### By actor

#### Authenticated user

![Authenticated user](./use-cases-authenticated_user.svg)

#### Campus administrator

![Campus administrator](./use-cases-campus_administrator.svg)

#### Course creator

![Course creator](./use-cases-course_creator.svg)

#### Integrator

![Integrator](./use-cases-integrator.svg)

#### Manager

![Manager](./use-cases-manager.svg)

#### Plugin developer

![Plugin developer](./use-cases-plugin_developer.svg)

#### Student

![Student](./use-cases-student.svg)

#### System

![System](./use-cases-system.svg)

#### Teacher

![Teacher](./use-cases-teacher.svg)

#### Visitor

![Visitor](./use-cases-visitor.svg)

The index and its diagrams are generated from the use-case cards (front matter: `actor`, `package`, `includes`, `extends`). Edit the cards, not this table.

## Conventions

- `specification.puml` is the behavioural source of truth of a use case: a statechart with the Actor/System conversation.
- `wireframes.puml` is the interface prototype, even when it holds a single screen.
- Each use-case folder holds `README.md`, `specification.puml` and `wireframes.puml`.
