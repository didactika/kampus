// ------------------------------------------------------------------------------
//
//     _  __    _    __  __ ____  _   _ ____
//    | |/ /   / \  |  \/  |  _ \| | | / ___|
//    | ' /   / _ \ | |\/| | |_) | | | \___ \
//    | . \  / ___ \| |  | |  __/| |_| |___) |
//    |_|\_\/_/   \_\_|  |_|_|    \___/|____/
//
//    Knowledge Academic Modular Platform for Universal Study
//
// ------------------------------------------------------------------------------
//
// This file is part of Kampus - https://github.com/didactika/kampus
//
// Kampus is free software: you can redistribute it and/or modify it under the terms of the
// GNU Affero General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// Kampus is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without
// even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License along with Kampus.
// If not, see <https://www.gnu.org/licenses/>.
//
// @package   kampus-server
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! A site with one of each thing the routes name.

use std::collections::BTreeMap;

use axum::http::Method;
use serde_json::{Value, json};

use crate::files::PNG;
use crate::site::Site;

/// Calls the API with a session and answers the body of a success.
pub(crate) async fn done(
    site: &Site,
    session: &str,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> Value {
    let answer = site
        .call(
            method,
            &format!("/api/v1{path}"),
            Some(session),
            &[("if-match", "\"1\"")],
            body,
        )
        .await;
    assert!(answer.status.is_success(), "{path}: {}", answer.body);
    answer.body
}

/// Makes something with a session and answers its id.
async fn made(site: &Site, session: &str, path: &str, body: Value) -> String {
    let made = done(site, session, Method::POST, path, Some(body)).await;
    made["id"]
        .as_str()
        .unwrap_or_else(|| panic!("{path}: {made}"))
        .to_owned()
}

/// The first id a table holds.
pub(crate) async fn first(site: &Site, module: &str, table: &str) -> String {
    let schema = site.db.prefix().schema(module);
    sqlx::query_scalar::<_, uuid::Uuid>(sqlx::AssertSqlSafe(format!(
        "select id from {schema}.\"{table}\" order by id limit 1"
    )))
    .fetch_one(site.db.pool())
    .await
    .unwrap_or_else(|error| panic!("{module}.{table}: {error}"))
    .to_string()
}

/// The file a session uploads to an area, waiting to be attached, and an upload still open.
async fn uploaded(site: &Site, session: &str, area: &str, content: &'static [u8]) -> (String, String) {
    let open = json!({
        "area": area, "scope": site.campus.to_string(), "name": "sample", "size": content.len(),
    });
    let upload = made(site, session, "/files/uploads", open.clone()).await;
    let path = format!("/files/uploads/{upload}");
    site.send_bytes(Method::PUT, &format!("/api/v1{path}"), session, content)
        .await;
    let file = made(site, session, &path, Value::Null).await;
    (file, made(site, session, "/files/uploads", open).await)
}

/// Gives each of some objects of the site the same identifier in another system.
async fn referenced(site: &Site, admin: &str, objects: &[(&str, &str)]) {
    for (path, id) in objects {
        done(
            site,
            admin,
            Method::PUT,
            &format!("{path}/{id}/references/sis"),
            Some(json!({ "external_id": "A-1" })),
        )
        .await;
    }
}

/// A course module of each plugin with routes of its own: a link shown inside its page, a folder with a folder in it, a choice
/// whose only option somebody chose, an assignment they handed work in to, a survey they answered and a forum with a discussion.
async fn plugins(site: &Site, (admin, section, author): (&str, &str, &str)) -> Vec<(&'static str, String)> {
    let sites = format!(
        "/api/v1/settings/scopes/{}/activity_link.embed_sites",
        site.campus
    );
    let allowed = site
        .call(
            Method::PUT,
            &sites,
            Some(admin),
            &[("if-match", "\"0\"")],
            Some(json!({ "value": "video.example.org" })),
        )
        .await;
    assert!(allowed.status.is_success(), "{}", allowed.body);
    let place = format!("/activities/sections/{section}/course-modules");
    let link = json!({
        "type": "activity_link",
        "title": "Lecture",
        "settings": { "address": "https://video.example.org/1", "opens": "inside" },
    });
    let link = made(site, admin, &place, link).await;
    let folder = json!({ "type": "activity_folder", "title": "Readings" });
    let folder = made(site, admin, &place, folder).await;
    let entries = format!("/activity_folder/folders/{folder}/entries");
    let inside = made(site, admin, &entries, json!({ "name": "Unit 1" })).await;
    let option = "018f0000-0000-7000-8000-000000000001";
    let choice = json!({
        "type": "activity_choice",
        "title": "Which day?",
        "settings": { "options": [{ "id": option, "text": "Monday", "places": 0 }] },
    });
    let choice = made(site, admin, &place, choice).await;
    let schema = site.db.prefix().schema("activity_choice");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "insert into {schema}.\"answer\" (id, course_module_id, option_id, account_id)
         values (gen_random_uuid(), '{choice}', '{option}', '{author}')"
    )))
    .execute(site.db.pool())
    .await
    .unwrap();
    let assignment = json!({ "type": "activity_assignment", "title": "My summer" });
    let assignment = made(site, admin, &place, assignment).await;
    let schema = site.db.prefix().schema("activity_assignment");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "insert into {schema}.\"submission\" (id, course_module_id, account_id, state, handed_in_at)
         values (gen_random_uuid(), '{assignment}', '{author}', 'submitted', now())"
    )))
    .execute(site.db.pool())
    .await
    .unwrap();
    let survey = survey(site, admin, (&place, author)).await;
    let mut ids = vec![
        ("links", link),
        ("folders", folder),
        ("entry", inside),
        ("choices", choice),
        ("option", option.to_owned()),
        ("assignments", assignment),
        ("work", author.to_owned()),
    ];
    ids.extend(survey);
    ids.extend(forum(site, admin, (&place, author)).await);
    ids
}

/// A forum with a discussion somebody wrote, whose first message is named by the paths of the forum alone.
async fn forum(site: &Site, admin: &str, (place, author): (&str, &str)) -> [(&'static str, String); 4] {
    let forum = json!({ "type": "activity_forum", "title": "Doubts" });
    let forum = made(site, admin, place, forum).await;
    let discussions = format!("/activity_forum/forums/{forum}/discussions");
    let said = json!({ "title": "The exam", "body": "<p>Which day is it?</p>" });
    done(site, admin, Method::POST, &discussions, Some(said)).await;
    let message = first(site, "activity_forum", "message").await;
    let schema = site.db.prefix().schema("activity_forum");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "update {schema}.\"message\" set account_id = '{author}'"
    )))
    .execute(site.db.pool())
    .await
    .unwrap();
    [
        ("forums", forum),
        ("discussions", first(site, "activity_forum", "discussion").await),
        ("/activity_forum/messages/{id}", message.clone()),
        ("/activity_forum/messages/{id}/versions", message),
    ]
}

/// A survey with names and a question, which somebody answered and whose questions are kept to be used again.
async fn survey(site: &Site, admin: &str, (place, answerer): (&str, &str)) -> [(&'static str, String); 4] {
    let question = "018f0000-0000-7000-8000-000000000002";
    let survey = json!({
        "type": "activity_survey",
        "title": "How is the course going?",
        "settings": { "anonymous": false },
    });
    let survey = made(site, admin, place, survey).await;
    let path = format!("/activity_survey/surveys/{survey}");
    let asked =
        json!({ "questions": [{ "id": question, "kind": "text", "text": "What would you change?" }] });
    done(
        site,
        admin,
        Method::PUT,
        &format!("{path}/questions"),
        Some(asked),
    )
    .await;
    let templates = format!("{path}/templates");
    let read = done(site, admin, Method::GET, &templates, None).await;
    let kept = json!({ "name": "End of term", "scope": read["places"][0]["scope"] });
    done(site, admin, Method::POST, &templates, Some(kept)).await;
    let schema = site.db.prefix().schema("activity_survey");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "insert into {schema}.\"response\" (id, course_module_id, account_id, submitted_at)
         values (gen_random_uuid(), '{survey}', '{answerer}', now())"
    )))
    .execute(site.db.pool())
    .await
    .unwrap();
    [
        ("surveys", survey),
        ("question", question.to_owned()),
        ("response", first(site, "activity_survey", "response").await),
        ("template", first(site, "activity_survey", "template").await),
    ]
}

/// A folder and a question of the bank of a course, which somebody wrote.
async fn questions(site: &Site, admin: &str, (scope, author): (&str, &str)) -> [(&'static str, String); 4] {
    let bank = format!("/questions/banks/{scope}");
    let folder = made(
        site,
        admin,
        &format!("{bank}/folders"),
        json!({ "name": "Unit 1" }),
    )
    .await;
    let question = json!({
        "type": "question_true_false",
        "question": { "text": "<p>The Moon goes round the Earth</p>", "mark": "1", "definition": { "right": true }, "ready": true },
    });
    let question = made(site, admin, &format!("{bank}/questions"), question).await;
    let schema = site.db.prefix().schema("questions");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "update {schema}.question_version set account_id = '{author}'"
    )))
    .execute(site.db.pool())
    .await
    .unwrap();
    [
        ("banks/{scope}", scope.to_owned()),
        ("folders/{folder}", folder),
        ("/questions/{question}", question.clone()),
        ("/questions/{question}/versions", question),
    ]
}

/// A site with one of each thing the routes name, most of them the administrator's, and their ids by what the paths
/// call them.
#[allow(clippy::too_many_lines, reason = "one thing after another")]
pub(crate) async fn furnished(site: &Site, admin: &str) -> BTreeMap<&'static str, String> {
    let campus = site.campus.to_string();
    let (category, course) = site.course(admin).await;
    let (account, lea) = site.learner(admin, "lea@example.org").await;
    let read = done(
        site,
        admin,
        Method::GET,
        &format!("/courses/courses/{course}"),
        None,
    )
    .await;
    let sections = done(
        site,
        admin,
        Method::GET,
        &format!("/courses/courses/{course}/sections"),
        None,
    )
    .await;
    let section = sections[0]["id"].as_str().unwrap().to_owned();
    let module = made(
        site,
        admin,
        &format!("/activities/sections/{section}/course-modules"),
        json!({ "type": "activities.file", "title": "Syllabus" }),
    )
    .await;
    let plugins = plugins(site, (admin, &section, &account)).await;
    let (file, upload) = uploaded(site, admin, "activities.material", b"syllabus").await;
    done(
        site,
        admin,
        Method::PUT,
        &format!("/activities/course-modules/{module}/file"),
        Some(json!({ "file": file })),
    )
    .await;
    let (picture, _) = uploaded(site, &lea, "users.picture", PNG).await;
    done(
        site,
        &lea,
        Method::PUT,
        "/users/me/picture",
        Some(json!({ "file": picture })),
    )
    .await;
    let exceptions = site.db.prefix().schema("activities");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "insert into {exceptions}.\"exception\" (id, course_module_id, account_id)
         values (gen_random_uuid(), '{module}', '{account}')"
    )))
    .execute(site.db.pool())
    .await
    .unwrap();
    let courses = site.db.prefix().schema("courses");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "insert into {courses}.\"course_mark\" (course_id, account_id, starred) values ('{course}', '{account}', true)"
    )))
    .execute(site.db.pool())
    .await
    .unwrap();
    let reports = site.db.prefix().schema("reports");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "insert into {reports}.\"export\" (id, scope_id, report, requested_by, choices, state)
         values (gen_random_uuid(), '{campus}', 'users.absent', '{account}', '{{}}', 'completed');
         with sent as (
             insert into {reports}.\"schedule\" (id, scope_id, report, owner_id, choices, every, next_at)
             values (gen_random_uuid(), '{campus}', 'users.absent', '{account}', '{{}}', 'week', now() + interval '7 days')
             returning id
         )
         insert into {reports}.\"schedule_reader\" (schedule_id, account_id) select id, '{account}' from sent"
    )))
    .execute(site.db.pool())
    .await
    .unwrap();
    let groups = format!("/courses/courses/{course}/groups");
    let group = made(site, admin, &groups, json!({ "name": "Morning" })).await;
    let sets = format!("/courses/courses/{course}/group-sets");
    let set = made(site, admin, &sets, json!({ "name": "Shifts" })).await;
    let instance = site.enrol(admin, &course, &account, "learner").await;
    site.context
        .service::<kampus_activities::Activities>()
        .unwrap()
        .note_visit(course.parse().unwrap(), None, account.parse().unwrap())
        .await
        .unwrap();
    done(
        site,
        admin,
        Method::POST,
        &format!("/courses/groups/{group}/members"),
        Some(json!({ "account": account })),
    )
    .await;
    uploaded(site, &lea, "users.picture", PNG).await;
    let enrolment = first(site, "enrol", "enrolment").await;
    let requests = site.db.prefix().schema("enrol");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "insert into {requests}.\"request\" (id, instance_id, account_id)
         select gen_random_uuid(), '{instance}', id from {}.\"account\" where username = 'admin'",
        site.db.prefix().schema("identity")
    )))
    .execute(site.db.pool())
    .await
    .unwrap();
    let removed = made(
        site,
        admin,
        &format!("/courses/courses/{course}/sections"),
        json!({ "title": "Removed" }),
    )
    .await;
    done(
        site,
        admin,
        Method::DELETE,
        &format!("/courses/sections/{removed}"),
        None,
    )
    .await;
    let rule = made(
        site,
        admin,
        &format!("/customise/scopes/{campus}/rules"),
        json!({
            "name": "Newcomers join their group",
            "trigger": "enrol.enrolment_created",
            "actions": [{ "action": "courses.add_to_group", "params": { "group": group } }],
        }),
    )
    .await;
    let import = made(
        site,
        admin,
        &format!("/customise/scopes/{campus}/imports"),
        json!({ "format": 1 }),
    )
    .await;
    done(
        site,
        admin,
        Method::PUT,
        &format!("/progress/courses/{course}/criteria"),
        Some(json!({ "criteria": [{ "kind": "role_approval", "role": site.roles["teacher"] }] })),
    )
    .await;
    let export = made(
        site,
        admin,
        &format!("/records/courses/{course}/exports"),
        json!({}),
    )
    .await;
    let search = made(
        site,
        admin,
        &format!("/courses/campuses/{campus}/saved-searches"),
        json!({ "code": "advanced", "labels": { "en": "Advanced" } }),
    )
    .await;
    let field = made(
        site,
        admin,
        &format!("/customise/scopes/{campus}/fields"),
        json!({ "kind": "courses.course", "code": "credits", "name": "Credits", "type": "integer" }),
    )
    .await;
    let template = made(
        site,
        admin,
        &format!("/customise/scopes/{campus}/templates"),
        json!({ "page_kind": "courses.course", "code": "plain", "labels": { "en": "Plain" } }),
    )
    .await;
    let dashboard = made(
        site,
        admin,
        &format!("/customise/scopes/{campus}/templates"),
        json!({ "page_kind": "customise.dashboard", "code": "calm", "labels": { "en": "Calm" } }),
    )
    .await;
    done(
        site,
        admin,
        Method::PUT,
        &format!("/customise/templates/{dashboard}/audiences"),
        Some(json!({ "accounts": [account] })),
    )
    .await;
    let me = done(site, &lea, Method::GET, "/identity/me", None).await;
    done(
        site,
        &lea,
        Method::PUT,
        &format!(
            "/customise/scopes/{}/layouts/customise.dashboard",
            me["scope"].as_str().unwrap()
        ),
        Some(json!({ "placements": [] })),
    )
    .await;
    let entry = made(
        site,
        admin,
        "/calendar/entries",
        json!({ "title": "Mine", "starts_at": "2027-01-10T10:00:00Z", "ends_at": "2027-01-10T11:00:00Z" }),
    )
    .await;
    let feed = done(
        site,
        admin,
        Method::POST,
        "/calendar/feeds",
        Some(json!({ "name": "Phone" })),
    )
    .await;
    let subscription = made(
        site,
        admin,
        &format!("/calendar/scopes/{campus}/subscriptions"),
        json!({ "url": "https://calendar.example.org/public.ics", "title": "Holidays" }),
    )
    .await;
    let conversation = made(
        site,
        admin,
        "/notify/conversations",
        json!({ "kind": "direct", "account": account }),
    )
    .await;
    let message = made(
        site,
        admin,
        &format!("/notify/conversations/{conversation}/messages"),
        json!({ "body": "Hello" }),
    )
    .await;
    let system_group = made(
        site,
        admin,
        &format!("/users/scopes/{campus}/system-groups"),
        json!({ "code": "staff", "name": "Staff" }),
    )
    .await;
    let record = made(
        site,
        admin,
        &format!("/records/courses/{course}/records/items"),
        json!({ "title": "Essay" }),
    )
    .await;
    done(
        site,
        admin,
        Method::PUT,
        &format!("/records/records/{record}/grades"),
        Some(json!({ "grades": [{ "account": account, "raw": 7 }] })),
    )
    .await;
    let record_category = made(
        site,
        admin,
        &format!("/records/courses/{course}/records/categories"),
        json!({ "name": "Essays" }),
    )
    .await;
    let deletion = made(
        site,
        &lea,
        "/privacy/requests",
        json!({ "kind": "deletion", "reason": "I am leaving" }),
    )
    .await;
    let hold = made(
        site,
        admin,
        "/privacy/holds",
        json!({ "account": account, "reason": "a court order" }),
    )
    .await;
    referenced(
        site,
        admin,
        &[
            ("/courses/courses", &course),
            ("/activities/course-modules", &module),
            ("/enrol/enrolments", &enrolment),
            ("/users/system-groups", &system_group),
        ],
    )
    .await;
    let bank = questions(site, admin, (read["scope"].as_str().unwrap(), &account)).await;
    let learner = site.roles["learner"].to_string();
    let mut ids = BTreeMap::from([
        ("campuses", campus.clone()),
        ("campus", campus.clone()),
        ("scopes", campus.clone()),
        ("scope", campus),
        (
            "/courses/scopes/{scope}",
            read["scope"].as_str().unwrap().to_owned(),
        ),
        ("categories", category.clone()),
        ("category", category),
        ("courses", course.clone()),
        ("course", course.clone()),
        ("{kind}", course),
        ("/courses/sections/{id}/restore", removed),
        ("rules", rule),
        ("imports", import),
        ("criteria", first(site, "progress", "criterion").await),
        ("exports", export),
        ("enrolment-requests", first(site, "enrol", "request").await),
        ("sections", section.clone()),
        ("section", section),
        ("course-modules", module),
        ("exceptions", first(site, "activities", "exception").await),
        ("groups", group.clone()),
        ("group", group),
        ("group-sets", set),
        ("enrolment-instances", instance),
        ("enrolments", enrolment),
        ("saved-searches", search),
        ("fields", field),
        ("templates", template),
        ("entries", entry),
        ("feeds", feed["feed"]["id"].as_str().unwrap().to_owned()),
        ("secret", feed["secret"].as_str().unwrap().to_owned()),
        ("subscriptions", subscription),
        ("conversations", conversation),
        ("messages", message),
        ("system-groups", system_group),
        ("records", record),
        ("record-categories", record_category),
        ("requests", deletion),
        ("holds", hold),
        ("files", file),
        ("uploads", upload),
        ("grant", first(site, "access", "grant").await),
        ("accounts", account.clone()),
        ("people", account.clone()),
        ("account", account.clone()),
        ("principal", account),
        ("role", learner),
    ]);
    ids.extend(plugins);
    ids.extend(bank);
    ids
}
