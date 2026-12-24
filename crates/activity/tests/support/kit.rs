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
// @package   kampus-activity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What every activity keeps, whatever it does: who reads it and who does not, that its conditions close its own
//! routes too, that seeing it as another role changes nothing, that what a person did is given to them and erased,
//! and that a course module is copied, started again, taken out and brought in whole.

use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::pin::Pin;

use axum::http::{Method, StatusCode};
use kampus_activities::{Activities, Exported, ExportedFile, ExportedPeople, ModuleId};
use kampus_courses::Place;
use kampus_files::{FileId, Files};
use kampus_module::{Identities, Module, PrivacyRun, feature};
use kampus_server::wiring::registry::MODULES;
use serde_json::{Value, json};
use uuid::Uuid;

use super::site::{Answer, Course, Person, Site, site};

/// Something done in a course module with a session; it answers the last thing the server said, whatever it was.
pub(crate) type Act = for<'s> fn(
    &'s Site,
    module: &'s str,
    session: &'s str,
) -> Pin<Box<dyn Future<Output = Answer> + Send + 's>>;

/// How a type is used.
pub(crate) struct Subject {
    /// Its code.
    pub(crate) code: &'static str,
    /// The settings a teacher adds it with.
    pub(crate) settings: fn() -> Value,
    /// What a teacher prepares in it before anybody comes, when it keeps more than settings.
    pub(crate) prepare: Option<Act>,
    /// The route of the plugin a learner reads it by, with `{module}`; none for a type without routes.
    pub(crate) read: Option<&'static str>,
    /// What a learner does in it; none for something that is only read.
    pub(crate) take_part: Option<Act>,
}

impl fmt::Debug for Subject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Subject")
            .field("code", &self.code)
            .finish_non_exhaustive()
    }
}

/// A course with a learner, where the checks add course modules of a type.
struct Stage<'s> {
    /// The type.
    subject: &'s Subject,
    /// The site.
    site: &'s Site,
    /// The course.
    course: Course,
    /// Who learns in it.
    learner: Person,
    /// Somebody of the campus who is not in it.
    outsider: Person,
}

/// Runs every check on a type.
///
/// # Panics
///
/// When it breaks one.
pub(crate) async fn keeps_the_contract(subject: &Subject) {
    let site = site().await;
    let stage = Stage {
        subject,
        site: &site,
        course: site.course("KIT1").await,
        learner: site.person("lea").await,
        outsider: site.person("otto").await,
    };
    site.enrol(&stage.course, "learner", &[&stage.learner]).await;
    stage.only_its_course_reads_it().await;
    stage.what_is_hidden_is_closed().await;
    stage.what_is_conditioned_is_closed().await;
    stage.seeing_it_as_a_learner_changes_nothing().await;
    stage.a_copy_has_what_teachers_prepared().await;
    stage.it_starts_again().await;
    stage.it_goes_to_another_course_whole().await;
    stage.what_a_person_did_is_theirs().await;
    stage.it_goes_for_good().await;
    site.drop().await;
}

/// Whether an answer closes the door, saying that there is nothing or that it is not allowed.
fn closed(answer: &Answer) -> bool {
    [StatusCode::NOT_FOUND, StatusCode::FORBIDDEN].contains(&answer.status)
}

/// The module that declares a type.
fn plugin(code: &str) -> &'static Module {
    MODULES
        .iter()
        .copied()
        .find(|m| m.activity_types.iter().any(|t| t.code == code))
        .expect("the type is in the build")
}

/// A value without what changes from one copy to another: each identifier is the order in which it first appears.
fn anonymous(value: &Value) -> Value {
    fn walk(value: &Value, seen: &mut HashMap<Uuid, usize>) -> Value {
        match value {
            Value::String(text) => {
                let mut text = text.clone();
                if let Ok(id) = Uuid::parse_str(&text) {
                    let next = seen.len();
                    text = format!("#{}", seen.entry(id).or_insert(next));
                }
                Value::String(text)
            }
            Value::Array(items) => items.iter().map(|v| walk(v, seen)).collect(),
            Value::Object(fields) => fields
                .iter()
                .map(|(key, v)| (key.clone(), walk(v, seen)))
                .collect(),
            other => other.clone(),
        }
    }
    walk(value, &mut HashMap::new())
}

impl Stage<'_> {
    /// Adds a course module, prepared as its teacher leaves it.
    async fn module(&self, title: &str) -> String {
        let added = self
            .site
            .add(&self.course, self.subject.code, title, (self.subject.settings)())
            .await
            .ok()
            .id();
        if let Some(prepare) = self.subject.prepare {
            prepare(self.site, &added, &self.site.admin).await.ok();
        }
        added
    }

    /// Reads a course module by the route of the plugin, or by that of every course module without one.
    async fn read(&self, module: &str, session: Option<&str>) -> Answer {
        let path = self
            .subject
            .read
            .unwrap_or("/activities/course-modules/{module}")
            .replace("{module}", module);
        self.site.call(Method::GET, &path, session, None).await
    }

    /// Takes a course module out, without what people did.
    async fn exported(&self, module: &str) -> Exported {
        let activities = self.site.context.service::<Activities>().unwrap();
        let id: ModuleId = module.parse().unwrap();
        activities
            .export_module(&self.site.administrator, id, &self.site.context)
            .await
            .unwrap()
    }

    /// Takes out what people did in a course module, part by part.
    async fn exported_people(&self, module: &str) -> Vec<ExportedPeople> {
        let activities = self.site.context.service::<Activities>().unwrap();
        let id: ModuleId = module.parse().unwrap();
        let mut parts: Vec<ExportedPeople> = Vec::new();
        loop {
            let after = parts.last().and_then(|part| part.next.clone());
            if !parts.is_empty() && after.is_none() {
                return parts;
            }
            let part = activities
                .export_people(
                    &self.site.administrator,
                    id,
                    after.as_ref(),
                    &self.site.context,
                )
                .await
                .unwrap();
            parts.push(part);
        }
    }

    /// What a course module has, to compare with another: without its identifiers.
    async fn content(&self, module: &str, people: bool) -> Value {
        let mut content = serde_json::to_value(self.exported(module).await).unwrap();
        content["module"].take();
        if people {
            let parts = self.exported_people(module).await;
            content["people"] = parts
                .into_iter()
                .map(|part| json!({ "keeper": part.keeper, "data": part.data, "files": part.files }))
                .collect();
        }
        anonymous(&content)
    }

    /// Nobody without a session, nor outside the course, reads it or takes part in it; a learner does.
    async fn only_its_course_reads_it(&self) {
        let module = self.module("Open").await;
        let nobody = self.read(&module, None).await;
        assert!(
            closed(&nobody) || nobody.status == StatusCode::UNAUTHORIZED,
            "without a session: {nobody:?}"
        );
        let outside = self.read(&module, Some(&self.outsider.session)).await;
        assert!(closed(&outside), "outside the course: {outside:?}");
        self.read(&module, Some(&self.learner.session)).await.ok();
        self.read(&module, Some(&self.site.admin)).await.ok();
        if let Some(act) = self.subject.take_part {
            let outside = act(self.site, &module, &self.outsider.session).await;
            assert!(closed(&outside), "outside the course: {outside:?}");
            act(self.site, &module, &self.learner.session).await.ok();
        }
    }

    /// A course module nobody is shown is not there for a learner, by any route.
    async fn what_is_hidden_is_closed(&self) {
        let module = self.module("Hidden").await;
        self.site
            .change(&module, json!({ "visibility": { "mode": "hidden" } }))
            .await
            .ok();
        self.is_closed(&module, "hidden").await;
    }

    /// The conditions of a course module close the routes of its type too, not only its page.
    async fn what_is_conditioned_is_closed(&self) {
        let module = self.module("Next century").await;
        self.site
            .put(
                &self.site.admin,
                &format!("/activities/course-modules/{module}/conditions"),
                json!({ "tree": {
                    "operator": "leaf", "kind": "activities.date", "params": { "opens_at": "2126-01-01T00:00:00Z" }
                } }),
            )
            .await
            .ok();
        if self.subject.read.is_some() {
            self.is_closed(&module, "conditioned").await;
        } else {
            let read = self.read(&module, Some(&self.learner.session)).await.ok();
            assert_eq!(read.body["available"], false, "conditioned: {read:?}");
            assert_eq!(read.body["settings"], json!({}), "conditioned: {read:?}");
        }
        self.read(&module, Some(&self.site.admin)).await.ok();
    }

    /// Checks that a learner neither reads a course module nor takes part in it.
    async fn is_closed(&self, module: &str, why: &str) {
        let read = self.read(module, Some(&self.learner.session)).await;
        assert!(closed(&read), "{why}: {read:?}");
        if let Some(act) = self.subject.take_part {
            let done = act(self.site, module, &self.learner.session).await;
            assert!(closed(&done), "{why}: {done:?}");
        }
    }

    /// A teacher who sees the course as a learner reads it and leaves nothing in it.
    async fn seeing_it_as_a_learner_changes_nothing(&self) {
        let module = self.module("Seen as").await;
        let before = self.content(&module, true).await;
        let session = self.site.session("admin").await;
        self.site.see_as(&session, &self.course, "learner").await;
        self.read(&module, Some(&session)).await.ok();
        if let Some(act) = self.subject.take_part {
            let done = act(self.site, &module, &session).await;
            assert_eq!(
                done.status,
                StatusCode::FORBIDDEN,
                "seeing it as a learner: {done:?}"
            );
        }
        assert_eq!(self.content(&module, true).await, before);
    }

    /// A copy has everything its teacher prepared and nothing of what people did.
    async fn a_copy_has_what_teachers_prepared(&self) {
        let declared = plugin(self.subject.code).activity_types;
        if !declared.iter().any(|t| t.has(feature::COPY)) {
            return;
        }
        let module = self.module("Copied").await;
        let prepared = self.content(&module, true).await;
        self.take_part(&module).await;
        let copied = self
            .site
            .post(
                &self.site.admin,
                &format!("/activities/course-modules/{module}/copy"),
                json!({ "section": self.course.section }),
            )
            .await
            .ok();
        assert_eq!(copied.body["title"], "Copied");
        let copy = copied.id();
        assert_eq!(self.content(&copy, true).await, prepared, "a copy");
        self.take_part(&copy).await;
    }

    /// Starting again takes what people did and leaves what its teacher prepared, and people may take part again.
    async fn it_starts_again(&self) {
        let module = self.module("Again").await;
        let prepared = self.content(&module, true).await;
        self.take_part(&module).await;
        self.site
            .post(
                &self.site.admin,
                &format!("/activities/course-modules/{module}/reset"),
                json!({}),
            )
            .await
            .ok();
        assert_eq!(self.content(&module, true).await, prepared, "started again");
        self.take_part(&module).await;
    }

    /// What is taken out is what is brought in, with and without what people did.
    async fn it_goes_to_another_course_whole(&self) {
        let module = self.module("Away").await;
        self.take_part(&module).await;
        let away = self.site.course("KIT2").await;
        self.site.enrol(&away, "learner", &[&self.learner]).await;
        let activities = self.site.context.service::<Activities>().unwrap();
        for people in [false, true] {
            let exported = self.exported(&module).await;
            let written = serde_json::to_string(&exported).unwrap();
            let mut identities = Identities::default();
            if people {
                identities.insert(Identities::ACCOUNT, self.learner.id, self.learner.id);
            }
            self.bring_files(&exported.files, &away, &mut identities).await;
            let brought = activities
                .import_module(
                    &self.site.administrator,
                    (away.section.parse().unwrap(), Place::Last),
                    &serde_json::from_str(&written).unwrap(),
                    &mut identities,
                    &self.site.context,
                )
                .await
                .unwrap();
            if people {
                for part in self.exported_people(&module).await {
                    self.bring_files(&part.files, &away, &mut identities).await;
                    let context = &self.site.context;
                    activities
                        .import_people(
                            &self.site.administrator,
                            brought.id,
                            &part,
                            &mut identities,
                            context,
                        )
                        .await
                        .unwrap();
                }
            }
            assert_eq!(
                self.content(&brought.id.to_string(), people).await,
                self.content(&module, people).await,
                "taken out and brought in, with people: {people}"
            );
        }
    }

    /// Stores the files of what was taken out in another course, as whoever brings a course in does first.
    async fn bring_files(&self, exported: &[ExportedFile], to: &Course, identities: &mut Identities) {
        let files = self.site.context.service::<Files>().unwrap();
        let mut conn = self.site.db.pool().acquire().await.unwrap();
        for file in exported {
            let brought = files
                .duplicate_in(&mut conn, FileId::from_uuid(file.id), to.scope.parse().unwrap())
                .await
                .unwrap();
            identities.insert(Identities::FILE, file.id, brought.id.as_uuid());
        }
    }

    /// A person is given what they did, and it goes with them.
    async fn what_a_person_did_is_theirs(&self) {
        let handlers = plugin(self.subject.code).privacy_handlers;
        if self.subject.take_part.is_none() || plugin(self.subject.code).name == "activities" {
            return;
        }
        assert!(!handlers.is_empty(), "what people do has a privacy handler");
        let module = self.module("Theirs").await;
        let asked = |category: &'static str, account: Uuid, purge: bool| PrivacyRun {
            category,
            account,
            services: &self.site.context,
            purge,
        };
        let mut told = false;
        for handler in handlers {
            let nothing = (handler.export)(asked(handler.code, self.outsider.id, false))
                .await
                .unwrap();
            let before = (handler.export)(asked(handler.code, self.learner.id, false))
                .await
                .unwrap();
            told |= before != nothing;
            (handler.erase)(asked(handler.code, self.learner.id, true))
                .await
                .unwrap();
            let after = (handler.export)(asked(handler.code, self.learner.id, false))
                .await
                .unwrap();
            assert_eq!(after, nothing, "{} after an erasure", handler.code);
        }
        assert!(told, "what a person did is given to them");
        self.read(&module, Some(&self.site.admin)).await.ok();
    }

    /// Removed for good, it is not there and nothing refuses it.
    async fn it_goes_for_good(&self) {
        let module = self.module("Gone").await;
        self.take_part(&module).await;
        let path = format!("/activities/course-modules/{module}");
        for path in [path.clone(), format!("{path}/bin")] {
            self.site
                .call(Method::DELETE, &path, Some(&self.site.admin), None)
                .await
                .ok();
        }
        let read = self.read(&module, Some(&self.site.admin)).await;
        assert!(closed(&read), "gone: {read:?}");
    }

    /// The learner takes part, where there is something to do.
    async fn take_part(&self, module: &str) {
        if let Some(act) = self.subject.take_part {
            act(self.site, module, &self.learner.session).await.ok();
        }
    }
}
