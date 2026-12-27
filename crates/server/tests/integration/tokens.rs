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
//! What an API token gets from every route of the API: only what it carries. A route that answers a token carrying
//! nothing for it, and that a visitor could not read either, fails here.

use std::collections::BTreeMap;

use axum::Router;
use axum::http::{Method, StatusCode};
use kampus_server::http::openapi::document;
use kampus_server::wiring::registry::{EXTERNAL, MODULES};
use serde_json::{Value, json};

use crate::furnished::furnished;
use crate::site::{Answer, site};

/// The operations that answer a token which carries nothing for them, and why that is right.
const ANSWERED: &[(&str, &str)] = &[
    ("GET /identity/me", "a token may ask whose it is"),
    (
        "GET /access/scopes/{scope}/path",
        "the tree of scopes is for whoever signs in",
    ),
    (
        "GET /files/files/{id}",
        "a material is for whoever signs in and sees its course module",
    ),
    (
        "POST /files/links",
        "it links only the files whoever signs in may read, as each would be read",
    ),
];

/// Where the paths start of the operations for whoever holds what they ask for, signed in or not.
const PUBLIC: &[(&str, &str)] = &[
    ("/identity/auth/", "signing in and the links identity mails"),
    ("/files/content/", "a link signed for a few minutes"),
    (
        "/calendar/feed/",
        "a secret address, its answer stamped with the moment it is read",
    ),
];

/// The queries the operations that need one are asked with.
const QUERIES: &[(&str, &str)] = &[
    ("/calendar/", "from=2027-01-01T00:00:00Z&to=2027-01-31T00:00:00Z"),
    (
        "/access/scopes/{scope}/explain",
        "principal={account}&permission=courses.course.view",
    ),
    ("/customise/scopes/{scope}/fields", "kind=courses.course"),
    ("/customise/scopes/{scope}/templates", "page_kind=courses.course"),
    ("/notify/recipients", "q=lea"),
    ("/activity_forum/forums/{id}/search", "search=exam"),
];

/// The words the paths take that are not ids, by the part of the path before them or by their name.
const WORDS: &[(&str, &str)] = &[
    ("brand/{kind}", "logo"),
    ("conversions/{kind}", "thumbnail"),
    ("menus/{kind}", "customise.main"),
    ("{kind}", "courses"),
    ("{system}", "sis"),
    ("{external_id}", "A-1"),
    ("{page_kind}", "courses.course"),
    ("fields/{code}", "credits"),
    ("terms/{code}", "courses.course"),
    ("flags/{code}", "courses.groups"),
    ("{key}", "courses.catalogue_size"),
    ("{type_code}", "notify.message_received"),
    ("{channel}", "mail"),
    ("{locale}", "en"),
    ("{at}", "2027-01-10T10:00:00Z"),
    ("reports/{code}", "users.absent"),
    ("{provider}", "0193a000-0000-7000-8000-000000000001"),
];

/// The bodies the simplest one a schema allows is not enough for.
pub(crate) fn body(operation: &str, ids: &BTreeMap<&str, String>) -> Option<Value> {
    Some(match operation {
        "POST /enrol/enrolment-instances/{id}/enrolments" => json!({ "accounts": [ids["account"]] }),
        "POST /identity/campuses/{campus}/accounts/transitions" => {
            json!({ "accounts": [ids["account"]], "to": "suspended" })
        }
        "POST /identity/accounts/{id}/transitions" => json!({ "to": "suspended" }),
        "POST /identity/campuses/{campus}/identity-providers" => json!({
            "issuer": "https://sign-in.example.org", "client": "kampus", "client_secret": "secret",
            "linking_policy": "subject_only",
        }),
        "POST /identity/me/tokens" | "POST /identity/accounts/{id}/tokens" => json!({
            "name": "wider",
            "scopes": [{ "permission": "courses.category.manage", "scope": ids["scope"] }],
        }),
        "PUT /progress/courses/{id}/criteria" => json!({ "criteria": [] }),
        "PUT /progress/course-modules/{id}/type-rules" => json!({ "rules": [] }),
        "PUT /customise/scopes/{scope}/templates/order" => {
            json!({ "page_kind": "courses.course", "templates": [ids["templates"]] })
        }
        "PUT /records/records/{id}/grades/{account}/override" => json!({ "value": "5" }),
        "POST /files/uploads" => json!({
            "area": "activities.material", "scope": ids["scope"], "name": "syllabus.txt", "size": 8,
        }),
        "POST /files/links" => json!({ "files": [ids["files"]] }),
        "PUT /activity_choice/choices/{id}/people/answers" => {
            json!({ "accounts": [ids["account"]], "options": [ids["option"]] })
        }
        "POST /calendar/entries" => json!({
            "title": "Mine", "starts_at": "2027-01-10T10:00:00Z", "ends_at": "2027-01-10T11:00:00Z",
        }),
        "POST /reports/scopes/{scope}/reports/{code}/schedules"
        | "PUT /reports/scopes/{scope}/schedules/{schedule}" => {
            json!({ "every": "week", "people": [ids["account"]] })
        }
        "POST /questions/banks/{scope}/questions" => json!({
            "type": "question_true_false", "question": question(),
        }),
        "PUT /questions/{question}" => question(),
        "POST /questions/banks/{scope}/copy" => {
            json!({ "questions": [uuid::Uuid::now_v7()], "to": ids["banks/{scope}"] })
        }
        "POST /questions/banks/{scope}/retire" => {
            json!({ "questions": [uuid::Uuid::now_v7()], "retired": true })
        }
        "POST /questions/banks/{scope}/move" | "POST /questions/banks/{scope}/delete" => {
            json!({ "questions": [uuid::Uuid::now_v7()] })
        }
        _ => return None,
    })
}

/// What a question of true or false says.
fn question() -> Value {
    json!({ "text": "<p>The Sun is a star</p>", "mark": "1", "definition": { "right": true }, "ready": true })
}

/// Every operation of the build, as its document describes them.
pub(crate) fn operations() -> Vec<(Method, String, Value)> {
    let context = kampus_module::ServiceContext::default();
    let router = MODULES
        .iter()
        .fold(Router::new(), |router, module| match module.routes {
            Some(routes) => router.nest(&format!("/{}", module.name), routes(&context)),
            None => router,
        });
    let described = document(&router, "/api/v1", MODULES, "0.1.0");
    let mut found = Vec::new();
    for (path, methods) in described["paths"].as_object().unwrap() {
        for (method, operation) in methods.as_object().unwrap() {
            let method = Method::from_bytes(method.to_uppercase().as_bytes()).unwrap();
            let body = operation["requestBody"]["content"]["application/json"]["schema"].clone();
            found.push((method, path.clone(), body));
        }
    }
    found
}

/// A value a schema accepts, with what it requires and nothing else; a field named as something of the site is it.
pub(crate) fn sample(name: &str, schema: &Value, ids: &BTreeMap<&str, String>) -> Value {
    if let Some(known) = ids.get(name) {
        return json!(known);
    }
    if let Some(first) = schema["enum"].get(0) {
        return first.clone();
    }
    if let Some(only) = schema.get("const") {
        return only.clone();
    }
    for choice in ["anyOf", "oneOf", "allOf"] {
        if let Some(first) = schema[choice].get(0) {
            return sample(name, first, ids);
        }
    }
    let kind = schema["type"].as_str().or_else(|| schema["type"][0].as_str());
    match kind {
        Some("object") => {
            let mut made = serde_json::Map::new();
            for field in schema["required"].as_array().into_iter().flatten() {
                let field = field.as_str().unwrap();
                made.insert(field.to_owned(), sample(field, &schema["properties"][field], ids));
            }
            Value::Object(made)
        }
        Some("array") => json!([]),
        Some("integer" | "number") => json!(1),
        Some("boolean") => json!(true),
        Some("string") => match schema["format"].as_str() {
            Some("uuid") => json!(uuid::Uuid::now_v7()),
            Some("date-time") => json!("2027-01-10T10:00:00Z"),
            _ => json!("sample"),
        },
        _ => json!({}),
    }
}

/// A path with its parameters filled in: with what the site has when it has it.
pub(crate) fn filled(path: &str, ids: &BTreeMap<&str, String>) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut before = "";
    for part in path.split('/') {
        let word = |name: &str| WORDS.iter().find(|(known, _)| *known == name);
        let after = format!("{before}/{part}");
        let known = match part.strip_prefix('{').and_then(|p| p.strip_suffix('}')) {
            None => Some(part.to_owned()),
            Some("id") => ids.get(path).or_else(|| ids.get(before)).cloned(),
            Some(name) => {
                let known = ids.get(path).or_else(|| ids.get(after.as_str()));
                known.or_else(|| ids.get(name)).cloned().or_else(|| {
                    word(&after)
                        .or_else(|| word(part))
                        .map(|(_, word)| (*word).to_owned())
                })
            }
        };
        parts.push(known.unwrap_or_else(|| uuid::Uuid::now_v7().to_string()));
        before = part;
    }
    let query = QUERIES
        .iter()
        .find(|(start, _)| path.starts_with(start))
        .map(|(_, query)| format!("?{}", query.replace("{account}", &ids["account"])));
    parts.join("/") + &query.unwrap_or_default()
}

/// Whether a path is of a plugin of others, of which the site of the test holds nothing.
fn foreign(path: &str) -> bool {
    MODULES
        .iter()
        .filter(|m| EXTERNAL.contains(&m.manifest.package))
        .any(|m| path.starts_with(&format!("/{}/", m.name)))
}

/// Whether an answer refuses the request for who makes it.
fn refused(answer: &Answer) -> bool {
    matches!(answer.status, StatusCode::FORBIDDEN | StatusCode::UNAUTHORIZED)
}

#[tokio::test]
async fn a_token_gets_from_every_route_only_what_it_carries_or_what_a_visitor_reads() {
    let site = site().await;
    let admin = site.session("admin").await;
    let ids = furnished(&site, &admin).await;
    let elsewhere = site
        .call(
            Method::POST,
            &format!("/api/v1/courses/campuses/{}/categories", site.campus),
            Some(&admin),
            &[],
            Some(json!({ "name": "Elsewhere" })),
        )
        .await;
    let elsewhere = elsewhere.body["scope"].as_str().unwrap().to_owned();
    let created = site
        .call(
            Method::POST,
            "/api/v1/identity/me/tokens",
            Some(&admin),
            &[],
            Some(json!({
                "name": "reader",
                "scopes": [{ "permission": "courses.category.manage", "scope": elsewhere }],
            })),
        )
        .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    let bearer = format!("Bearer {}", created.body["token"].as_str().unwrap());

    let mut open = Vec::new();
    // Whoever runs the site takes away what a token does not find, so what is taken away is asked for at the end.
    let mut operations = operations();
    operations.sort_by_key(|(method, ..)| *method == Method::DELETE);
    for (method, path, schema) in operations {
        let name = format!("{method} {path}");
        let uri = format!("/api/v1{}", filled(&path, &ids));
        let body = body(&name, &ids).or_else(|| (!schema.is_null()).then(|| sample("", &schema, &ids)));
        let versioned = [("authorization", bearer.as_str()), ("if-match", "\"1\"")];
        let token = site
            .call(method.clone(), &uri, None, &versioned, body.clone())
            .await;
        if refused(&token) || PUBLIC.iter().any(|(start, _)| path.starts_with(start)) {
            continue;
        }
        if token.status == StatusCode::NOT_FOUND {
            // Not found is a refusal only of what is there for someone: whoever runs the site reads it or, when it is not
            // read, the same request of theirs finds it, or goes further before something else is missing.
            let read = site.call(Method::GET, &uri, Some(&admin), &[], None).await;
            if read.status.is_success() || foreign(&path) {
                continue;
            }
            let theirs = site
                .call(method.clone(), &uri, Some(&admin), &versioned[1..], body.clone())
                .await;
            if theirs.status != StatusCode::NOT_FOUND || theirs.code() != token.code() {
                continue;
            }
        }
        let visitor = site.call(method.clone(), &uri, None, &versioned[1..], body).await;
        if visitor.status == token.status && token.status.is_success() && visitor.body == token.body {
            continue;
        }
        if ANSWERED.iter().any(|(known, _)| *known == name) {
            continue;
        }
        open.push(format!("{name}: {} {}", token.status, token.code()));
    }
    assert!(open.is_empty(), "{} operations:\n{}", open.len(), open.join("\n"));
    site.drop().await;
}
