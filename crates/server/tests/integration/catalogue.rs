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

//! The catalogue of a campus searched in the server, as a client sees it: words, categories with their
//! subcategories, facets and their counts, orders and pages, what is hidden and to whom, the configuration of a
//! campus and its categories, and saved searches.

use axum::http::{Method, StatusCode, header};
use serde_json::{Value, json};

use crate::site::{Answer, Site, site};

impl Site {
    /// Creates a category, under a parent when given; returns its id.
    async fn category_in(&self, admin: &str, parent: Option<&str>, name: &str, code: &str) -> String {
        let made = self
            .call(
                Method::POST,
                &format!("/api/v1/courses/campuses/{}/categories", self.campus),
                Some(admin),
                &[],
                Some(json!({ "name": name, "code": code, "parent": parent })),
            )
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        made.body["id"].as_str().unwrap().to_owned()
    }

    /// Creates a course in a category and publishes it; returns its id.
    async fn published(&self, admin: &str, category: &str, fields: Value) -> String {
        let course = self.draft(admin, category, fields).await;
        let read = self
            .call(
                Method::GET,
                &format!("/api/v1/courses/courses/{course}"),
                Some(admin),
                &[],
                None,
            )
            .await;
        let etag = read.headers[header::ETAG].to_str().unwrap().to_owned();
        let published = self
            .call(
                Method::PUT,
                &format!("/api/v1/courses/courses/{course}/state"),
                Some(admin),
                &[("if-match", &etag)],
                Some(json!({ "to": "published" })),
            )
            .await;
        assert_eq!(published.status, StatusCode::OK, "{}", published.body);
        course
    }

    /// Creates a course in a category, as a draft; returns its id.
    async fn draft(&self, admin: &str, category: &str, fields: Value) -> String {
        let made = self
            .call(
                Method::POST,
                &format!("/api/v1/courses/categories/{category}/courses"),
                Some(admin),
                &[],
                Some(fields),
            )
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        made.body["id"].as_str().unwrap().to_owned()
    }

    /// Adds a custom field of courses to the campus; returns its id.
    async fn course_field(&self, admin: &str, spec: Value) -> String {
        let mut spec = spec;
        spec["kind"] = json!("courses.course");
        let made = self
            .call(
                Method::POST,
                &format!("/api/v1/customise/scopes/{}/fields", self.campus),
                Some(admin),
                &[],
                Some(spec),
            )
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        made.body["id"].as_str().unwrap().to_owned()
    }

    /// Sets the value of a custom field of a course.
    async fn set_field(&self, admin: &str, course: &str, code: &str, value: Value) {
        let set = self
            .call(
                Method::PUT,
                &format!("/api/v1/courses/courses/{course}/fields/{code}"),
                Some(admin),
                &[],
                Some(json!({ "value": value })),
            )
            .await;
        assert_eq!(set.status, StatusCode::OK, "{}", set.body);
    }

    /// Reads the catalogue of the campus with a query.
    async fn catalogue(&self, session: &str, query: &str) -> Answer {
        self.call(
            Method::GET,
            &format!("/api/v1/courses/campuses/{}/catalogue?{query}", self.campus),
            Some(session),
            &[],
            None,
        )
        .await
    }

    /// Reads the catalogue of the campus with a query, which must answer.
    async fn found(&self, session: &str, query: &str) -> Value {
        let read = self.catalogue(session, query).await;
        assert_eq!(read.status, StatusCode::OK, "{query}: {}", read.body);
        read.body
    }

    /// Replaces the configuration of the catalogue of the campus, or of a category.
    async fn configure(&self, admin: &str, category: Option<&str>, config: Value) -> Answer {
        let uri = match category {
            Some(category) => format!("/api/v1/courses/categories/{category}/catalogue/config"),
            None => format!("/api/v1/courses/campuses/{}/catalogue/config", self.campus),
        };
        self.call(Method::PUT, &uri, Some(admin), &[], Some(config)).await
    }

    /// Hides a category; returns its scope.
    async fn hide(&self, admin: &str, category: &str) -> String {
        let read = self
            .call(
                Method::GET,
                &format!("/api/v1/courses/categories/{category}"),
                Some(admin),
                &[],
                None,
            )
            .await;
        let etag = read.headers[header::ETAG].to_str().unwrap().to_owned();
        let hidden = self
            .call(
                Method::PUT,
                &format!("/api/v1/courses/categories/{category}"),
                Some(admin),
                &[("if-match", &etag)],
                Some(json!({ "name": read.body["name"], "code": read.body["code"], "visibility": { "mode": "hidden" } })),
            )
            .await;
        assert_eq!(hidden.status, StatusCode::OK, "{}", hidden.body);
        hidden.body["scope"].as_str().unwrap().to_owned()
    }

    /// The scope of a category.
    async fn scope_of(&self, admin: &str, category: &str) -> String {
        let read = self
            .call(
                Method::GET,
                &format!("/api/v1/courses/categories/{category}"),
                Some(admin),
                &[],
                None,
            )
            .await;
        assert_eq!(read.status, StatusCode::OK, "{}", read.body);
        read.body["scope"].as_str().unwrap().to_owned()
    }

    /// Grants a role of the campus to an account in a scope.
    async fn grant(&self, admin: &str, scope: &str, role: &str, account: &str) {
        let granted = self
            .call(
                Method::POST,
                &format!("/api/v1/access/scopes/{scope}/grants"),
                Some(admin),
                &[],
                Some(json!({ "role": self.roles[role], "principal": account })),
            )
            .await;
        assert_eq!(granted.status, StatusCode::CREATED, "{}", granted.body);
    }

    /// Sets the value of a permission for a role of the campus in a scope.
    pub(crate) async fn set_override(
        &self,
        admin: &str,
        scope: &str,
        role: &str,
        permission: &str,
        value: &str,
    ) {
        let set = self
            .call(
                Method::PUT,
                &format!(
                    "/api/v1/access/scopes/{scope}/overrides/{}/{permission}",
                    self.roles[role]
                ),
                Some(admin),
                &[("if-match", "\"0\"")],
                Some(json!({ "value": value })),
            )
            .await;
        assert_eq!(set.status, StatusCode::NO_CONTENT, "{}", set.body);
    }
}

/// The full names of the courses of a page, in order.
fn names(page: &Value) -> Vec<String> {
    page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["full_name"].as_str().unwrap().to_owned())
        .collect()
}

/// A facet of a page, by code.
fn facet<'a>(page: &'a Value, code: &str) -> &'a Value {
    page["facets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["code"] == code)
        .unwrap_or_else(|| panic!("no facet {code} in {page}"))
}

/// The counts of the values of a facet, by code.
fn counts(facet: &Value) -> Vec<(String, u64)> {
    facet["values"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            (
                v["code"].as_str().unwrap().to_owned(),
                v["count"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[tokio::test]
async fn every_word_is_found_ignoring_case_and_accents_in_courses_and_their_categories() {
    let site = site().await;
    let admin = site.session("admin").await;
    let sciences = site.category_in(&admin, None, "Ciencias", "CIE").await;
    let letters = site.category_in(&admin, None, "Letras", "LET").await;
    site.published(
        &admin,
        &sciences,
        json!({ "short_name": "FIS", "full_name": "Física Cuántica" }),
    )
    .await;
    site.published(
        &admin,
        &sciences,
        json!({ "short_name": "QUI", "full_name": "Química", "summary": "Con laboratorio" }),
    )
    .await;
    site.published(
        &admin,
        &letters,
        json!({ "short_name": "ART", "full_name": "Arte 100% en línea" }),
    )
    .await;
    site.published(
        &admin,
        &letters,
        json!({ "short_name": "ART2", "full_name": "Arte 1000 en línea" }),
    )
    .await;

    assert_eq!(names(&site.found(&admin, "q=FISICA").await), ["Física Cuántica"]);
    assert_eq!(
        names(&site.found(&admin, "q=ciencias%20quimica").await),
        ["Química"],
        "one word in the category, the other in the course"
    );
    assert_eq!(
        names(&site.found(&admin, "q=LABORATORIO").await),
        ["Química"],
        "the summary counts"
    );
    assert_eq!(
        names(&site.found(&admin, "q=qui").await),
        ["Química"],
        "a word is found inside another"
    );
    assert_eq!(
        names(&site.found(&admin, "q=100%25").await),
        ["Arte 100% en línea"],
        "a wildcard is taken as it is"
    );
    assert_eq!(
        site.found(&admin, "q=letras").await["total"],
        2,
        "the names of the categories count"
    );
    assert_eq!(
        site.found(&admin, "q=fisica%20letras").await["total"],
        0,
        "every word must be found"
    );

    let read = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/categories/{letters}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    let etag = read.headers[header::ETAG].to_str().unwrap().to_owned();
    let renamed = site
        .call(
            Method::PUT,
            &format!("/api/v1/courses/categories/{letters}"),
            Some(&admin),
            &[("if-match", &etag)],
            Some(json!({ "name": "Humanidades", "code": "HUM" })),
        )
        .await;
    assert_eq!(renamed.status, StatusCode::OK, "{}", renamed.body);
    assert_eq!(
        site.found(&admin, "q=humanidades").await["total"],
        2,
        "a renamed category is found by its new name"
    );
    assert_eq!(site.found(&admin, "q=letras").await["total"], 0);
    site.drop().await;
}

#[tokio::test]
async fn a_category_takes_its_subcategories_and_the_facets_count_over_the_other_filters() {
    let site = site().await;
    let admin = site.session("admin").await;
    let science = site.category_in(&admin, None, "Science", "SCI").await;
    let physics = site.category_in(&admin, Some(&science), "Physics", "PHY").await;
    let arts = site.category_in(&admin, None, "Arts", "ART").await;
    site.published(
        &admin,
        &science,
        json!({ "short_name": "S1", "full_name": "Method" }),
    )
    .await;
    site.published(
        &admin,
        &physics,
        json!({ "short_name": "P1", "full_name": "Optics" }),
    )
    .await;
    site.published(
        &admin,
        &physics,
        json!({ "short_name": "P2", "full_name": "Mechanics" }),
    )
    .await;
    site.published(
        &admin,
        &arts,
        json!({ "short_name": "A1", "full_name": "Drawing" }),
    )
    .await;
    site.draft(
        &admin,
        &arts,
        json!({ "short_name": "A2", "full_name": "Sculpture" }),
    )
    .await;

    let page = site.found(&admin, &format!("category={science}")).await;
    assert_eq!(page["total"], 3, "the courses of its subcategories too: {page}");
    let categories = facet(&page, "category");
    assert_eq!(categories["kind"], "category");
    let top: Vec<(String, u64)> = counts(categories);
    assert_eq!(
        top,
        [(science.clone(), 3), (arts.clone(), 2)],
        "counted without the category asked for, in their order"
    );
    assert_eq!(categories["values"][0]["selected"], true);
    assert_eq!(
        counts(&json!({ "values": categories["values"][0]["children"] })),
        [(physics.clone(), 2)],
        "with its subcategories"
    );
    assert_eq!(
        counts(facet(&page, "state")),
        [("published".to_owned(), 3)],
        "the states counted inside the category asked for"
    );

    let drafts = site.found(&admin, &format!("category={arts}&state=draft")).await;
    assert_eq!(names(&drafts), ["Sculpture"]);
    assert_eq!(
        counts(facet(&drafts, "state")),
        [("draft".to_owned(), 1), ("published".to_owned(), 1)],
        "the states of the category, whatever state is asked for"
    );
    let path = &site.found(&admin, "q=optics").await["items"][0]["category"];
    assert_eq!(path["path"], json!(["Science", "Physics"]));

    let inside = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/categories/{science}/catalogue"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(inside.status, StatusCode::OK, "{}", inside.body);
    assert_eq!(
        inside.body["total"], 3,
        "the catalogue of a category holds its subtree"
    );
    assert_eq!(
        counts(facet(&inside.body, "category")),
        [(physics, 2)],
        "from its subcategories down"
    );
    site.drop().await;
}

#[tokio::test]
async fn choices_of_one_field_widen_and_choices_of_two_fields_narrow() {
    let site = site().await;
    let admin = site.session("admin").await;
    let category = site.category_in(&admin, None, "Science", "SCI").await;
    let level = site
        .course_field(
            &admin,
            json!({ "code": "level", "name": "Level", "type": "choice",
                    "choices": [{ "code": "basic", "label": "Basic" }, { "code": "advanced", "label": "Advanced" }] }),
        )
        .await;
    let topics = site
        .course_field(
            &admin,
            json!({ "code": "topics", "name": "Topics", "type": "choices",
                    "choices": [{ "code": "math", "label": "Mathematics" }, { "code": "art", "label": "Art" }] }),
        )
        .await;
    let online = site
        .course_field(
            &admin,
            json!({ "code": "online", "name": "Online", "type": "boolean" }),
        )
        .await;
    let a = site
        .published(
            &admin,
            &category,
            json!({ "short_name": "A", "full_name": "Algebra" }),
        )
        .await;
    let b = site
        .published(
            &admin,
            &category,
            json!({ "short_name": "B", "full_name": "Bauhaus geometry" }),
        )
        .await;
    let c = site
        .published(
            &admin,
            &category,
            json!({ "short_name": "C", "full_name": "Colour" }),
        )
        .await;
    site.set_field(&admin, &a, "level", json!("basic")).await;
    site.set_field(&admin, &a, "topics", json!(["math"])).await;
    site.set_field(&admin, &a, "online", json!(true)).await;
    site.set_field(&admin, &b, "level", json!("advanced")).await;
    site.set_field(&admin, &b, "topics", json!(["math", "art"])).await;
    site.set_field(&admin, &c, "level", json!("advanced")).await;
    site.set_field(&admin, &c, "topics", json!(["art"])).await;
    site.set_field(&admin, &c, "online", json!(false)).await;
    let set = site
        .configure(
            &admin,
            None,
            json!({ "facets": [{ "field": level }, { "field": topics }, { "field": online }],
                    "card": [{ "field": level }, { "attribute": "code" }] }),
        )
        .await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.body);

    let both = site.found(&admin, "field.level=basic&field.level=advanced").await;
    assert_eq!(both["total"], 3, "any choice of one field");
    let narrow = site.found(&admin, "field.level=advanced&field.topics=math").await;
    assert_eq!(names(&narrow), ["Bauhaus geometry"], "every field");
    assert_eq!(
        counts(facet(&narrow, "field.level")),
        [("basic".to_owned(), 1), ("advanced".to_owned(), 1)],
        "a field counted over the others"
    );
    assert_eq!(
        counts(facet(&narrow, "field.topics")),
        [("math".to_owned(), 1), ("art".to_owned(), 2)]
    );
    assert_eq!(facet(&narrow, "field.level")["values"][0]["label"], "Basic");
    assert_eq!(names(&site.found(&admin, "field.online=false").await), ["Colour"]);
    assert_eq!(
        counts(facet(&site.found(&admin, "").await, "field.online")),
        [("true".to_owned(), 1), ("false".to_owned(), 1)]
    );

    let card = site.found(&admin, "q=algebra").await;
    assert_eq!(
        card["card"],
        json!([{ "code": "field.level", "label": "Level" }, { "code": "code", "label": "code" }])
    );
    assert_eq!(
        card["items"][0]["fields"],
        json!({ "field.level": "Basic", "code": null }),
        "a choice shows its label"
    );
    site.drop().await;
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn orders_pages_and_totals_come_from_the_server() {
    let site = site().await;
    let admin = site.session("admin").await;
    let category = site.category_in(&admin, None, "Science", "SCI").await;
    let hours = site
        .course_field(
            &admin,
            json!({ "code": "hours", "name": "Hours", "type": "integer" }),
        )
        .await;
    for (short, full, starts, value) in [
        ("E", "Ecology", Some("2026-03-01T00:00:00Z"), Some(40)),
        ("A", "Astronomy", None, Some(10)),
        ("D", "Dynamics", Some("2026-01-01T00:00:00Z"), None),
        ("C", "Chemistry", Some("2026-02-01T00:00:00Z"), Some(25)),
        ("B", "Botany", None, Some(5)),
    ] {
        let course = site
            .published(&admin, &category, json!({ "short_name": short, "full_name": full, "code": format!("Z{short}"), "starts_at": starts }))
            .await;
        if let Some(value) = value {
            site.set_field(&admin, &course, "hours", json!(value)).await;
        }
    }
    let default = site.found(&admin, "").await;
    assert_eq!(
        names(&default),
        ["Astronomy", "Botany", "Chemistry", "Dynamics", "Ecology"]
    );
    assert_eq!(
        (
            default["sort"].clone(),
            default["view"].clone(),
            default["size"].clone(),
            default["truncated"].clone()
        ),
        (json!("name"), json!("grid"), json!(12), json!(false))
    );
    assert_eq!(
        names(&site.found(&admin, "sort=starts").await),
        ["Dynamics", "Chemistry", "Ecology", "Astronomy", "Botany"],
        "the earliest first, those without a start last"
    );
    let unknown = site.catalogue(&admin, "sort=hours").await;
    assert_eq!(
        unknown.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "only the orders offered"
    );

    let set = site
        .configure(
            &admin,
            None,
            json!({ "sorts": [{ "field": hours, "descending": true }, { "attribute": "name" }, { "attribute": "newest" }] }),
        )
        .await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.body);
    let by_hours = site.found(&admin, "").await;
    assert_eq!(by_hours["sort"], "field.hours", "the first order is the default");
    assert_eq!(
        names(&by_hours),
        ["Ecology", "Chemistry", "Astronomy", "Botany", "Dynamics"],
        "the most hours first, those without any last"
    );
    assert_eq!(
        names(&site.found(&admin, "sort=newest").await)[0],
        "Botany",
        "the newest first"
    );

    let settings = site.context.service::<kampus_settings::Settings>().unwrap();
    settings
        .set_as_operator("customise.page_sizes", site.campus, Some(json!("2, 4")), false)
        .await
        .unwrap();
    assert_eq!(
        names(&site.found(&admin, "size=2&page=2").await),
        ["Astronomy", "Botany"],
        "a custom field orders every course before the page is cut"
    );
    let second = site.found(&admin, "sort=name&size=2&page=2").await;
    assert_eq!(names(&second), ["Chemistry", "Dynamics"]);
    assert_eq!(
        (
            second["total"].clone(),
            second["page"].clone(),
            second["sizes"].clone()
        ),
        (json!(5), json!(2), json!([2, 4]))
    );
    assert_eq!(
        site.found(&admin, "sort=name&size=2&page=3").await["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let every = site.found(&admin, "size=0").await;
    assert_eq!(
        (every["items"].as_array().unwrap().len(), every["size"].clone()),
        (5, json!(0))
    );
    let odd = site.catalogue(&admin, "size=3").await;
    assert_eq!(
        odd.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "only the sizes offered"
    );
    let zero = site.catalogue(&admin, "page=0").await;
    assert_eq!(zero.status, StatusCode::UNPROCESSABLE_ENTITY, "pages start at 1");
    settings
        .set_as_operator("courses.catalogue_size", site.campus, Some(json!(4)), false)
        .await
        .unwrap();
    settings
        .set_as_operator("courses.catalogue_view", site.campus, Some(json!("list")), false)
        .await
        .unwrap();
    let configured = site.found(&admin, "").await;
    assert_eq!(
        (
            configured["size"].clone(),
            configured["view"].clone(),
            configured["items"].as_array().unwrap().len()
        ),
        (json!(4), json!("list"), 4)
    );
    site.drop().await;
}

#[tokio::test]
async fn hidden_courses_and_categories_reach_only_who_sees_them() {
    let site = site().await;
    let admin = site.session("admin").await;
    let open = site.category_in(&admin, None, "Open", "OPN").await;
    let closed = site.category_in(&admin, None, "Closed", "CLO").await;
    site.published(&admin, &open, json!({ "short_name": "S", "full_name": "Shown" }))
        .await;
    let hidden = site
        .published(
            &admin,
            &open,
            json!({ "short_name": "H", "full_name": "Hidden course", "visibility": { "mode": "hidden" } }),
        )
        .await;
    site.published(
        &admin,
        &closed,
        json!({ "short_name": "I", "full_name": "In a hidden category" }),
    )
    .await;
    let read = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/categories/{closed}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    let etag = read.headers[header::ETAG].to_str().unwrap().to_owned();
    let hide = site
        .call(
            Method::PUT,
            &format!("/api/v1/courses/categories/{closed}"),
            Some(&admin),
            &[("if-match", &etag)],
            Some(json!({ "name": "Closed", "code": "CLO", "visibility": { "mode": "hidden" } })),
        )
        .await;
    assert_eq!(hide.status, StatusCode::OK, "{}", hide.body);
    let (lea_account, lea) = site.learner(&admin, "lea@example.org").await;
    let (tom_account, tom) = site.learner(&admin, "tom@example.org").await;
    site.enrol(&admin, &hidden, &lea_account, "learner").await;
    site.enrol(&admin, &hidden, &tom_account, "teacher").await;

    let learner = site.found(&lea, "").await;
    assert_eq!(
        names(&learner),
        ["Shown"],
        "a learner sees only what is shown: {learner}"
    );
    assert_eq!(
        counts(facet(&learner, "category")),
        [(open.clone(), 1)],
        "nor counts the rest"
    );
    let teacher = site.found(&tom, "").await;
    assert_eq!(
        names(&teacher),
        ["Hidden course", "Shown"],
        "a teacher sees the hidden course they teach"
    );
    assert_eq!(teacher["total"], 2, "and counts only those");
    assert_eq!(teacher["items"][0]["hidden"], true);
    let everyone = site.found(&admin, "").await;
    assert_eq!(
        names(&everyone),
        ["Hidden course", "In a hidden category", "Shown"]
    );
    let flags: Vec<Value> = everyone["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["hidden"].clone())
        .collect();
    assert_eq!(
        flags,
        [json!(true), json!(true), json!(false)],
        "marked hidden for who may see them"
    );
    let refused = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/categories/{closed}/catalogue"),
            Some(&lea),
            &[],
            None,
        )
        .await;
    assert_eq!(
        refused.status,
        StatusCode::NOT_FOUND,
        "a hidden category is not there for a learner"
    );
    site.drop().await;
}

#[tokio::test]
async fn drafts_reach_only_who_may_change_the_course_or_see_its_hidden_courses() {
    let site = site().await;
    let admin = site.session("admin").await;
    let category = site.category_in(&admin, None, "Science", "SCI").await;
    site.published(
        &admin,
        &category,
        json!({ "short_name": "P", "full_name": "Published" }),
    )
    .await;
    let draft = site
        .draft(
            &admin,
            &category,
            json!({ "short_name": "D", "full_name": "Draft" }),
        )
        .await;
    site.draft(
        &admin,
        &category,
        json!({ "short_name": "O", "full_name": "Other draft" }),
    )
    .await;
    let (lea_account, lea) = site.learner(&admin, "lea@example.org").await;
    let (tom_account, tom) = site.learner(&admin, "tom@example.org").await;
    let (nora_account, nora) = site.learner(&admin, "nora@example.org").await;
    site.enrol(&admin, &draft, &lea_account, "learner").await;
    site.enrol(&admin, &draft, &tom_account, "teacher").await;
    site.enrol(&admin, &draft, &nora_account, "non_editing_teacher")
        .await;
    let lea_page = site.found(&lea, "").await;
    assert_eq!(names(&lea_page), ["Published"], "a learner never sees a draft");
    assert_eq!(lea_page["total"], 1, "nor counts one");
    assert_eq!(counts(facet(&lea_page, "state")), [("published".to_owned(), 1)]);
    let teacher = site.found(&tom, "").await;
    assert_eq!(
        names(&teacher),
        ["Draft", "Published"],
        "a teacher sees the draft they change, not another"
    );
    assert_eq!(teacher["total"], 2);
    assert_eq!(teacher["items"][0]["hidden"], true);
    let observer = site.found(&nora, "").await;
    assert_eq!(
        (names(&observer), observer["total"].clone()),
        (vec!["Draft".to_owned(), "Published".to_owned()], json!(2)),
        "and so does who sees the hidden courses there without changing them"
    );
    let admin_page = site.found(&admin, "state=draft").await;
    assert_eq!(names(&admin_page), ["Draft", "Other draft"]);
    site.drop().await;
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn a_forbid_below_a_grant_leaves_its_courses_out_of_the_page_the_total_and_the_facets() {
    let site = site().await;
    let admin = site.session("admin").await;
    let open = site.category_in(&admin, None, "Open", "OPN").await;
    let staff = site.category_in(&admin, None, "Staff only", "STF").await;
    site.published(&admin, &open, json!({ "short_name": "S", "full_name": "Shown" }))
        .await;
    site.published(
        &admin,
        &open,
        json!({ "short_name": "H", "full_name": "Hidden here", "visibility": { "mode": "hidden" } }),
    )
    .await;
    site.published(
        &admin,
        &staff,
        json!({ "short_name": "PAY", "full_name": "Payroll" }),
    )
    .await;
    site.draft(
        &admin,
        &staff,
        json!({ "short_name": "BUD", "full_name": "Budget" }),
    )
    .await;
    let staff_scope = site.hide(&admin, &staff).await;
    let (mia_account, mia) = site.learner(&admin, "mia@example.org").await;
    site.grant(&admin, &site.campus.to_string(), "manager", &mia_account)
        .await;
    assert_eq!(
        site.found(&mia, "").await["total"],
        4,
        "a manager of the campus sees every course"
    );

    for permission in ["courses.hidden.view", "courses.course.update"] {
        site.set_override(&admin, &staff_scope, "manager", permission, "forbid")
            .await;
    }
    let page = site.found(&mia, "").await;
    assert_eq!(
        names(&page),
        ["Hidden here", "Shown"],
        "a forbid below the grant takes the courses of its category out: {page}"
    );
    assert_eq!(page["total"], 2, "out of the total");
    assert_eq!(
        counts(facet(&page, "category")),
        [(open.clone(), 2)],
        "and out of the facets, which do not name their category"
    );
    assert_eq!(counts(facet(&page, "state")), [("published".to_owned(), 2)]);
    assert_eq!(
        site.found(&mia, "q=payroll").await["total"],
        0,
        "nor are they found by their words"
    );
    let inside = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/categories/{staff}/catalogue"),
            Some(&mia),
            &[],
            None,
        )
        .await;
    assert_eq!(inside.status, StatusCode::NOT_FOUND, "{}", inside.body);
    site.drop().await;
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn a_forbid_on_a_course_a_hidden_category_and_a_frozen_one_keep_what_they_hold_out() {
    let site = site().await;
    let admin = site.session("admin").await;
    let open = site.category_in(&admin, None, "Open", "OPN").await;
    let staff = site.category_in(&admin, None, "Staff only", "STF").await;
    let frozen = site.category_in(&admin, None, "Closed year", "CLS").await;
    site.published(&admin, &open, json!({ "short_name": "S", "full_name": "Shown" }))
        .await;
    let secret = site
        .published(
            &admin,
            &open,
            json!({ "short_name": "H", "full_name": "Hidden here", "visibility": { "mode": "hidden" } }),
        )
        .await;
    site.draft(
        &admin,
        &open,
        json!({ "short_name": "D", "full_name": "Drafted" }),
    )
    .await;
    site.draft(
        &admin,
        &staff,
        json!({ "short_name": "BUD", "full_name": "Budget" }),
    )
    .await;
    site.draft(
        &admin,
        &frozen,
        json!({ "short_name": "OLD", "full_name": "Old plan" }),
    )
    .await;
    site.hide(&admin, &staff).await;
    let (mia_account, mia) = site.learner(&admin, "mia@example.org").await;
    site.grant(&admin, &site.campus.to_string(), "manager", &mia_account)
        .await;
    let all = site.found(&mia, "").await;
    assert_eq!(
        all["total"], 5,
        "a manager of the campus sees every course: {all}"
    );

    let secret_scope = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/courses/{secret}"),
            Some(&admin),
            &[],
            None,
        )
        .await
        .body["scope"]
        .as_str()
        .unwrap()
        .to_owned();
    site.set_override(&admin, &secret_scope, "manager", "courses.hidden.view", "forbid")
        .await;
    let page = site.found(&mia, "").await;
    assert_eq!(
        page["total"], 4,
        "a forbid on the course itself takes it out of the total: {page}"
    );
    assert!(
        !names(&page).contains(&"Hidden here".to_owned()),
        "and of the page: {page}"
    );
    assert_eq!(
        site.found(&mia, "q=hidden").await["total"],
        0,
        "nor is it found by its words"
    );

    site.set_override(
        &admin,
        &site.campus.to_string(),
        "manager",
        "courses.hidden.view",
        "forbid",
    )
    .await;
    let page = site.found(&mia, "").await;
    assert_eq!(
        names(&page),
        ["Drafted", "Old plan", "Shown"],
        "who may change courses but not see hidden ones gets the drafts that are shown, never one of a hidden category: {page}"
    );
    assert!(
        counts(facet(&page, "category"))
            .iter()
            .all(|(id, _)| *id != staff),
        "nor the hidden category in the facet: {page}"
    );

    let frozen_scope = site.scope_of(&admin, &frozen).await;
    let access = site.context.service::<kampus_access::Access>().unwrap();
    let mut conn = site.db.pool().acquire().await.unwrap();
    access
        .set_frozen_in(
            &mut conn,
            kampus_access::ScopeId::from_uuid(uuid::Uuid::parse_str(&frozen_scope).unwrap()),
            true,
        )
        .await
        .unwrap();
    drop(conn);
    let page = site.found(&mia, "").await;
    assert_eq!(
        names(&page),
        ["Drafted", "Shown"],
        "a frozen category refuses changing its courses, so its drafts reach only who sees hidden courses: {page}"
    );
    assert_eq!(page["total"], 2);
    site.drop().await;
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn an_allow_set_below_for_a_role_held_above_opens_the_hidden_courses_and_drafts_there() {
    let site = site().await;
    let admin = site.session("admin").await;
    let sciences = site.category_in(&admin, None, "Sciences", "SCI").await;
    let arts = site.category_in(&admin, None, "Arts", "ART").await;
    site.published(
        &admin,
        &sciences,
        json!({ "short_name": "GEN", "full_name": "Genetics" }),
    )
    .await;
    site.draft(
        &admin,
        &sciences,
        json!({ "short_name": "BOT", "full_name": "Botany draft" }),
    )
    .await;
    site.published(
        &admin,
        &arts,
        json!({ "short_name": "DRA", "full_name": "Drawing" }),
    )
    .await;
    site.published(
        &admin,
        &arts,
        json!({ "short_name": "HID", "full_name": "Hidden art", "visibility": { "mode": "hidden" } }),
    )
    .await;
    site.draft(
        &admin,
        &arts,
        json!({ "short_name": "ADR", "full_name": "Art draft" }),
    )
    .await;
    let sciences_scope = site.hide(&admin, &sciences).await;
    let arts_scope = site.scope_of(&admin, &arts).await;
    let campus = site.campus.to_string();
    let (tutor_account, tutor) = site.learner(&admin, "tutor@example.org").await;
    site.grant(&admin, &campus, "manager", &tutor_account).await;
    for permission in ["courses.hidden.view", "courses.course.update"] {
        site.set_override(&admin, &campus, "manager", permission, "deny")
            .await;
    }
    assert_eq!(
        names(&site.found(&tutor, "").await),
        ["Drawing"],
        "without either permission, only what is shown"
    );

    site.set_override(&admin, &sciences_scope, "manager", "courses.hidden.view", "allow")
        .await;
    let page = site.found(&tutor, "").await;
    assert_eq!(
        names(&page),
        ["Botany draft", "Drawing", "Genetics"],
        "an allow in a category opens its hidden courses and its drafts: {page}"
    );
    assert_eq!(page["total"], 3);
    let inside = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/categories/{sciences}/catalogue"),
            Some(&tutor),
            &[],
            None,
        )
        .await;
    assert_eq!(inside.status, StatusCode::OK, "{}", inside.body);
    assert_eq!(
        names(&inside.body),
        ["Botany draft", "Genetics"],
        "the catalogue of the category too"
    );

    site.set_override(&admin, &arts_scope, "manager", "courses.course.update", "allow")
        .await;
    assert_eq!(
        names(&site.found(&tutor, "").await),
        ["Art draft", "Botany draft", "Drawing", "Genetics"],
        "changing courses opens the drafts, not the hidden courses"
    );
    site.drop().await;
}

#[tokio::test]
async fn private_fields_and_fields_of_another_type_are_refused() {
    let site = site().await;
    let admin = site.session("admin").await;
    let category = site.category_in(&admin, None, "Science", "SCI").await;
    let secret = site
        .course_field(
            &admin,
            json!({ "code": "secret", "name": "Secret", "type": "choice", "visibility": "private",
                    "choices": [{ "code": "x", "label": "X" }] }),
        )
        .await;
    let notes = site
        .course_field(
            &admin,
            json!({ "code": "notes", "name": "Notes", "type": "text" }),
        )
        .await;
    let private = site
        .configure(&admin, None, json!({ "facets": [{ "field": secret }] }))
        .await;
    assert_eq!(
        private.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "{}",
        private.body
    );
    assert_eq!(private.code(), "courses.catalogue_field");
    let on_card = site
        .configure(&admin, None, json!({ "card": [{ "field": secret }] }))
        .await;
    assert_eq!(on_card.status, StatusCode::UNPROCESSABLE_ENTITY, "nor on a card");
    let text_facet = site
        .configure(&admin, None, json!({ "facets": [{ "field": notes }] }))
        .await;
    assert_eq!(
        text_facet.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "a text does not narrow"
    );
    let attribute = site
        .configure(&admin, None, json!({ "facets": [{ "attribute": "newest" }] }))
        .await;
    assert_eq!(
        attribute.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "an order is not a facet"
    );
    let text_sort = site
        .configure(&admin, None, json!({ "sorts": [{ "field": notes }] }))
        .await;
    assert_eq!(
        text_sort.status,
        StatusCode::OK,
        "a text orders: {}",
        text_sort.body
    );
    let asked = site.catalogue(&admin, "field.secret=x").await;
    assert_eq!(
        asked.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "a private field does not narrow"
    );

    let (_, lea) = site.learner(&admin, "lea@example.org").await;
    let below = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/categories/{category}/catalogue/config"),
            Some(&lea),
            &[],
            None,
        )
        .await;
    assert_eq!(
        below.status,
        StatusCode::FORBIDDEN,
        "only who manages categories reads it"
    );
    site.drop().await;
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn a_category_inherits_the_configuration_of_its_campus_until_it_sets_its_own() {
    let site = site().await;
    let admin = site.session("admin").await;
    let category = site.category_in(&admin, None, "Science", "SCI").await;
    site.published(
        &admin,
        &category,
        json!({ "short_name": "P", "full_name": "Physics", "code": "PHY", "language_code": "en" }),
    )
    .await;
    let fresh = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/categories/{category}/catalogue/config"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(fresh.status, StatusCode::OK, "{}", fresh.body);
    assert_eq!(fresh.body["facets"]["from"], Value::Null, "the default");
    let codes = |list: &Value| -> Vec<String> {
        list["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["code"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(codes(&fresh.body["facets"]), ["category", "state"]);
    assert_eq!(codes(&fresh.body["sorts"]), ["name", "starts", "code"]);

    let campus = site
        .configure(
            &admin,
            None,
            json!({ "facets": [{ "attribute": "state" }], "card": [{ "attribute": "code" }] }),
        )
        .await;
    assert_eq!(campus.status, StatusCode::OK, "{}", campus.body);
    let own = site
        .configure(
            &admin,
            Some(&category),
            json!({ "facets": [{ "attribute": "language" }] }),
        )
        .await;
    assert_eq!(own.status, StatusCode::OK, "{}", own.body);
    assert_eq!(codes(&own.body["facets"]), ["language"]);
    assert_eq!(
        own.body["card"]["from"],
        json!(site.campus.to_string()),
        "the card of the campus"
    );
    let inside = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/categories/{category}/catalogue"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(counts(facet(&inside.body, "language")), [("en".to_owned(), 1)]);
    assert_eq!(inside.body["items"][0]["fields"], json!({ "code": "PHY" }));
    let campus_page = site.found(&admin, "").await;
    assert_eq!(campus_page["facets"].as_array().unwrap().len(), 1);
    assert_eq!(facet(&campus_page, "state")["kind"], "state");

    let scope = kampus_access::ScopeId::from_uuid(site.scope_of(&admin, &category).await.parse().unwrap());
    site.context
        .service::<kampus_settings::Settings>()
        .unwrap()
        .set_as_operator("courses.catalogue_view", scope, Some(json!("list")), false)
        .await
        .unwrap();
    let listed = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/categories/{category}/catalogue"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(
        (
            listed.body["view"].clone(),
            site.found(&admin, "").await["view"].clone()
        ),
        (json!("list"), json!("grid")),
        "a category lays its catalogue out its own way"
    );

    let reset = site
        .call(
            Method::DELETE,
            &format!("/api/v1/courses/categories/{category}/catalogue/config"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(reset.status, StatusCode::OK, "{}", reset.body);
    assert_eq!(codes(&reset.body["facets"]), ["state"], "back to the campus");
    assert_eq!(reset.body["facets"]["from"], json!(site.campus.to_string()));
    site.drop().await;
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn saved_searches_apply_and_lose_the_categories_and_choices_that_disappear() {
    let site = site().await;
    let admin = site.session("admin").await;
    let science = site.category_in(&admin, None, "Science", "SCI").await;
    let physics = site.category_in(&admin, Some(&science), "Physics", "PHY").await;
    let empty = site.category_in(&admin, None, "Empty", "EMP").await;
    let level = site
        .course_field(
            &admin,
            json!({ "code": "level", "name": "Level", "type": "choice",
                    "choices": [{ "code": "basic", "label": "Basic" }, { "code": "advanced", "label": "Advanced" }] }),
        )
        .await;
    let optics = site
        .published(
            &admin,
            &physics,
            json!({ "short_name": "O", "full_name": "Optics" }),
        )
        .await;
    let waves = site
        .published(
            &admin,
            &physics,
            json!({ "short_name": "W", "full_name": "Waves" }),
        )
        .await;
    site.published(
        &admin,
        &science,
        json!({ "short_name": "M", "full_name": "Method" }),
    )
    .await;
    site.set_field(&admin, &optics, "level", json!("advanced")).await;
    site.set_field(&admin, &waves, "level", json!("basic")).await;

    let searches = format!("/api/v1/courses/campuses/{}/saved-searches", site.campus);
    let created = site
        .call(
            Method::POST,
            &searches,
            Some(&admin),
            &[],
            Some(json!({ "code": "advanced_physics", "labels": { "en": "Advanced physics", "es": "Física avanzada" },
                         "categories": [physics, empty], "fields": { "level": ["advanced"] }, "view": "list" })),
        )
        .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    let id = created.body["id"].as_str().unwrap().to_owned();
    let other = site
        .call(
            Method::POST,
            &searches,
            Some(&admin),
            &[],
            Some(json!({ "code": "everything", "labels": { "en": "Everything" } })),
        )
        .await;
    assert_eq!(other.status, StatusCode::CREATED, "{}", other.body);
    let taken = site
        .call(
            Method::POST,
            &searches,
            Some(&admin),
            &[],
            Some(json!({ "code": "everything", "labels": { "en": "Again" } })),
        )
        .await;
    assert_eq!(taken.status, StatusCode::CONFLICT);
    let wrong = site
        .call(
            Method::POST,
            &searches,
            Some(&admin),
            &[],
            Some(json!({ "code": "wrong", "labels": { "en": "Wrong" }, "fields": { "level": ["expert"] }, "sort": "hours" })),
        )
        .await;
    assert_eq!(wrong.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", wrong.body);

    let applied = site.found(&admin, "search=advanced_physics&locale=es").await;
    assert_eq!(names(&applied), ["Optics"]);
    assert_eq!(
        (applied["search"].clone(), applied["view"].clone()),
        (json!("advanced_physics"), json!("list"))
    );
    assert_eq!(
        applied["searches"],
        json!([{ "code": "advanced_physics", "label": "Física avanzada" }, { "code": "everything", "label": "Everything" }])
    );
    assert_eq!(
        names(
            &site
                .found(&admin, "search=advanced_physics&field.level=basic")
                .await
        ),
        ["Waves"],
        "what the query says replaces what the saved search says"
    );
    let gone = site.found(&admin, "search=nothing").await;
    assert_eq!(
        (gone["total"].clone(), gone["search"].clone()),
        (json!(3), Value::Null),
        "the whole catalogue"
    );

    let read = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/categories/{empty}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    let etag = read.headers[header::ETAG].to_str().unwrap().to_owned();
    let deleted = site
        .call(
            Method::DELETE,
            &format!("/api/v1/courses/categories/{empty}"),
            Some(&admin),
            &[("if-match", &etag)],
            None,
        )
        .await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT, "{}", deleted.body);
    let field_gone = site
        .call(
            Method::DELETE,
            &format!("/api/v1/customise/fields/{level}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(field_gone.status, StatusCode::NO_CONTENT, "{}", field_gone.body);
    let kept = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/saved-searches/{id}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(kept.status, StatusCode::OK, "{}", kept.body);
    assert_eq!(
        kept.body["categories"],
        json!([physics]),
        "the deleted category is gone from it"
    );
    assert_eq!(
        kept.body["fields"],
        json!({}),
        "and the choices of the deleted field"
    );
    assert_eq!(
        names(&site.found(&admin, "search=advanced_physics").await),
        ["Optics", "Waves"]
    );

    let order = site
        .call(
            Method::PUT,
            &format!("{searches}/order"),
            Some(&admin),
            &[],
            Some(json!({ "searches": [other.body["id"], id] })),
        )
        .await;
    assert_eq!(order.status, StatusCode::OK, "{}", order.body);
    assert_eq!(order.body[0]["code"], "everything");
    let etag = kept.headers[header::ETAG].to_str().unwrap().to_owned();
    let stale = site
        .call(
            Method::DELETE,
            &format!("/api/v1/courses/saved-searches/{id}"),
            Some(&admin),
            &[("if-match", &etag)],
            None,
        )
        .await;
    assert_eq!(
        stale.status,
        StatusCode::PRECONDITION_FAILED,
        "reordering changed it"
    );
    let (_, lea) = site.learner(&admin, "lea@example.org").await;
    let listed = site.call(Method::GET, &searches, Some(&lea), &[], None).await;
    assert_eq!(
        listed.body.as_array().unwrap().len(),
        2,
        "whoever reads the catalogue reads them"
    );
    let refused = site
        .call(
            Method::POST,
            &searches,
            Some(&lea),
            &[],
            Some(json!({ "code": "mine", "labels": { "en": "Mine" } })),
        )
        .await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    site.drop().await;
}
