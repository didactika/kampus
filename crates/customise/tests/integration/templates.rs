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
// @package   kampus-customise
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! One test per behaviour of page templates, against PostgreSQL: which arrangement a page resolves to when templates
//! reach it, the audiences of each kind customisation keeps, previews as a person, who reads a personal page, and how
//! far a template reaches before its bulk application.

use std::collections::BTreeMap;

use kampus_access::{Actor, PrincipalId, RoleId, ScopeId, ScopeKind};
use kampus_common::ErrorKind;
use kampus_customise::{AudienceSpec, Layout, NewTemplate, Origin, Placement, RoleAudience, TemplateId};

use crate::world::{World, world};

/// The personal page of these tests.
const HOME: &str = "testing.home";

/// The page of these tests that is not personal.
const PAGE: &str = "testing.page";

/// A clock two rows high and three columns wide, starting at a column of the first row.
fn clock(x: u16) -> Placement {
    Placement {
        widget: "testing.clock".to_owned(),
        x,
        y: 0,
        w: 3,
        h: 2,
        pinned: false,
        locked: false,
        held: false,
        grows: false,
        settings: BTreeMap::new(),
        permission: None,
    }
}

/// The same placement, locked for the scopes below.
fn locked(placement: Placement) -> Placement {
    Placement {
        locked: true,
        ..placement
    }
}

/// The principal of an actor.
fn principal(actor: &Actor) -> PrincipalId {
    match actor {
        Actor::Principal(p) | Actor::ViewAs(p, _) => *p,
        Actor::Visitor(_) => panic!("a visitor has no principal"),
    }
}

/// The columns the widgets of a layout start at, in reading order.
fn columns(layout: &Layout) -> Vec<u16> {
    layout.placements.iter().map(|p| p.x).collect()
}

/// The template a layout comes from, if any.
fn template_of(layout: &Layout) -> Option<TemplateId> {
    match layout.origin {
        Origin::Template { template, .. } => Some(template),
        _ => None,
    }
}

impl World {
    /// A template of a page kind in a scope, created by the administrator and arranged as given.
    async fn template(
        &self,
        scope: ScopeId,
        page_kind: &str,
        code: &str,
        placements: Vec<Placement>,
    ) -> TemplateId {
        let created = self
            .customise
            .create_template(
                &self.admin,
                scope,
                NewTemplate {
                    page_kind: page_kind.to_owned(),
                    code: code.to_owned(),
                    labels: BTreeMap::from([("en".to_owned(), code.to_owned())]),
                    from: None,
                    locked: false,
                },
            )
            .await
            .unwrap();
        let id = created.summary.id;
        self.customise
            .set_template_layout(&self.admin, id, placements, false)
            .await
            .unwrap();
        id
    }

    /// Gives a template an audience.
    async fn give(&self, template: TemplateId, spec: AudienceSpec) {
        self.customise
            .set_audiences(&self.admin, template, spec)
            .await
            .unwrap();
    }

    /// Gives a template to some people.
    async fn give_to(&self, template: TemplateId, people: &[&Actor]) {
        self.give(
            template,
            AudienceSpec {
                accounts: people.iter().map(|a| principal(a)).collect(),
                ..AudienceSpec::default()
            },
        )
        .await;
    }

    /// The home of a person as they see it.
    async fn home(&self, person: &Actor, scope: ScopeId) -> Layout {
        self.customise.layout(person, HOME, scope).await.unwrap()
    }
}

#[tokio::test]
async fn an_own_arrangement_beats_an_unlocked_template_and_a_locked_one_imposes_itself() {
    let w = world().await;
    let c = &w.customise;
    c.set_layout(&w.admin, HOME, w.campus, vec![clock(0)], false)
        .await
        .unwrap();
    let newcomers = w.template(w.campus, HOME, "newcomers", vec![clock(6)]).await;
    w.give_to(newcomers, &[&w.person]).await;
    let given = w.home(&w.person, w.person_scope).await;
    assert_eq!(
        given.origin,
        Origin::Template {
            template: newcomers,
            scope: w.campus,
            locked: false
        }
    );
    assert_eq!(columns(&given), vec![6], "the template stands in for the campus");
    assert!(given.editable, "and the person may still arrange their own home");
    let unreached = w.home(&w.other, w.other_scope).await;
    assert_eq!(
        unreached.origin,
        Origin::Scope {
            scope: w.campus,
            locked: false
        },
        "who it does not reach keeps the campus's"
    );
    c.set_layout(&w.person, HOME, w.person_scope, vec![clock(3)], false)
        .await
        .unwrap();
    let own = w.home(&w.person, w.person_scope).await;
    assert_eq!(
        columns(&own),
        vec![3],
        "an own arrangement beats a template that does not lock"
    );
    c.set_template_layout(&w.admin, newcomers, vec![clock(6)], true)
        .await
        .unwrap();
    let imposed = w.home(&w.person, w.person_scope).await;
    assert_eq!(columns(&imposed), vec![6], "a locked template imposes itself");
    assert!(!imposed.editable);
    let refused = c
        .set_layout(&w.person, HOME, w.person_scope, Vec::new(), false)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "customise.locked_above");
    c.set_template_layout(&w.admin, newcomers, vec![clock(6)], false)
        .await
        .unwrap();
    assert_eq!(
        columns(&w.home(&w.person, w.person_scope).await),
        vec![3],
        "the own arrangement was kept and comes back"
    );
    c.reset_layout(&w.person, HOME, w.person_scope).await.unwrap();
    assert_eq!(
        template_of(&w.home(&w.person, w.person_scope).await),
        Some(newcomers),
        "going back gives the person what reaches them"
    );
    w.drop().await;
}

#[tokio::test]
async fn the_first_template_in_order_wins_and_a_nearer_owner_beats_a_higher_one() {
    let w = world().await;
    let c = &w.customise;
    let first = w.template(w.campus, HOME, "first", vec![clock(0)]).await;
    let second = w.template(w.campus, HOME, "second", vec![clock(6)]).await;
    w.give_to(first, &[&w.person]).await;
    w.give_to(second, &[&w.person]).await;
    assert_eq!(template_of(&w.home(&w.person, w.person_scope).await), Some(first));
    let ordered = c
        .order_templates(&w.admin, w.campus, HOME, &[second, first])
        .await
        .unwrap();
    assert_eq!(
        ordered.iter().map(|t| t.id).collect::<Vec<_>>(),
        vec![second, first]
    );
    assert_eq!(
        template_of(&w.home(&w.person, w.person_scope).await),
        Some(second),
        "the order is the priority"
    );
    let partial = c
        .order_templates(&w.admin, w.campus, HOME, &[second])
        .await
        .unwrap_err();
    assert_eq!(partial.code(), "customise.template_order");

    let campus_wide = w.template(w.campus, PAGE, "campus", vec![clock(0)]).await;
    let category_wide = w.template(w.category, PAGE, "category", vec![clock(6)]).await;
    for template in [campus_wide, category_wide] {
        w.give(
            template,
            AudienceSpec {
                places: vec![w.course],
                ..AudienceSpec::default()
            },
        )
        .await;
    }
    let page = c.layout(&w.admin, PAGE, w.section).await.unwrap();
    assert_eq!(
        template_of(&page),
        Some(category_wide),
        "templates of different owners never compete by order: the nearer one stands in nearer"
    );
    c.set_template_layout(&w.admin, campus_wide, vec![clock(0)], true)
        .await
        .unwrap();
    let page = c.layout(&w.admin, PAGE, w.section).await.unwrap();
    assert_eq!(
        template_of(&page),
        Some(campus_wide),
        "a higher one wins only when it locks"
    );
    w.drop().await;
}

#[tokio::test]
async fn locks_of_the_scopes_above_the_owner_still_hold_over_a_template() {
    let w = world().await;
    let c = &w.customise;
    let banner = Placement {
        widget: "testing.banner".to_owned(),
        ..locked(clock(9))
    };
    c.set_layout(&w.admin, PAGE, w.campus, vec![banner], false)
        .await
        .unwrap();
    let science = w
        .template(w.category, PAGE, "science", vec![locked(clock(0))])
        .await;
    w.give(
        science,
        AudienceSpec {
            places: vec![w.course],
            ..AudienceSpec::default()
        },
    )
    .await;
    let page = c.layout(&w.admin, PAGE, w.course).await.unwrap();
    assert_eq!(template_of(&page), Some(science));
    assert!(
        page.placements
            .iter()
            .any(|p| p.widget == "testing.banner" && p.held),
        "the campus still holds its locked widget over the template"
    );
    c.set_layout(&w.admin, PAGE, w.course, Vec::new(), false)
        .await
        .unwrap();
    let own = c.layout(&w.admin, PAGE, w.course).await.unwrap();
    assert_eq!(
        own.origin,
        Origin::Scope {
            scope: w.course,
            locked: false
        }
    );
    let held: Vec<&str> = own
        .placements
        .iter()
        .filter(|p| p.held)
        .map(|p| p.widget.as_str())
        .collect();
    assert!(
        held.contains(&"testing.clock") && held.contains(&"testing.banner"),
        "the locked widgets of the template and of the campus hold over the own arrangement: {held:?}"
    );
    c.set_layout(&w.admin, PAGE, w.campus, Vec::new(), true)
        .await
        .unwrap();
    let page = c.layout(&w.admin, PAGE, w.course).await.unwrap();
    assert_eq!(
        page.origin,
        Origin::Scope {
            scope: w.campus,
            locked: true
        },
        "a campus that locks the whole page wins over the template of a category below it"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_template_of_a_course_page_reaches_the_pages_under_its_places_only() {
    let w = world().await;
    let c = &w.customise;
    let science = w.template(w.category, PAGE, "science", vec![clock(0)]).await;
    w.give(
        science,
        AudienceSpec {
            places: vec![w.course],
            ..AudienceSpec::default()
        },
    )
    .await;
    assert_eq!(
        template_of(&c.layout(&w.admin, PAGE, w.section).await.unwrap()),
        Some(science),
        "a page under the place"
    );
    let elsewhere = w
        .access
        .create_scope(w.category, ScopeKind::Course)
        .await
        .unwrap();
    assert_eq!(
        c.layout(&w.admin, PAGE, elsewhere).await.unwrap().origin,
        Origin::Declared,
        "a course it does not name"
    );
    assert_eq!(
        c.layout(&w.admin, PAGE, w.category).await.unwrap().origin,
        Origin::Declared,
        "nor the default of its owner"
    );
    let people = c
        .set_audiences(
            &w.admin,
            science,
            AudienceSpec {
                accounts: vec![principal(&w.person)],
                ..AudienceSpec::default()
            },
        )
        .await
        .unwrap_err();
    assert_eq!(
        people.code(),
        "customise.audience_kind",
        "a page that is not personal reaches no people"
    );
    let not_a_place = c
        .set_audiences(
            &w.admin,
            science,
            AudienceSpec {
                places: vec![w.section],
                ..AudienceSpec::default()
            },
        )
        .await
        .unwrap_err();
    assert_eq!(not_a_place.code(), "customise.audience_kind");
    let campus_template = w.template(w.campus, PAGE, "wide", Vec::new()).await;
    let other_campus = w
        .access
        .create_scope(w.platform, ScopeKind::Campus)
        .await
        .unwrap();
    let far = w
        .access
        .create_scope(other_campus, ScopeKind::Category)
        .await
        .unwrap();
    let outside = c
        .set_audiences(
            &w.admin,
            campus_template,
            AudienceSpec {
                places: vec![far],
                ..AudienceSpec::default()
            },
        )
        .await
        .unwrap_err();
    assert_eq!(outside.code(), "customise.audience_outside");
    w.drop().await;
}

#[tokio::test]
async fn a_template_reaches_holders_of_a_role_within_a_scope_and_people_with_a_role_in_a_place() {
    let w = world().await;
    let learners = w.template(w.campus, HOME, "learners", vec![clock(6)]).await;
    let learner: RoleId = w.roles["learner"];
    w.give(
        learners,
        AudienceSpec {
            roles: vec![RoleAudience {
                role: learner,
                within: Some(w.category),
            }],
            ..AudienceSpec::default()
        },
    )
    .await;
    assert_eq!(template_of(&w.home(&w.person, w.person_scope).await), None);
    w.access
        .grant_for_module("setup", learner, w.course, principal(&w.person), None)
        .await
        .unwrap();
    assert_eq!(
        template_of(&w.home(&w.person, w.person_scope).await),
        Some(learners),
        "a grant of the role in a course of the category"
    );
    assert_eq!(template_of(&w.home(&w.other, w.other_scope).await), None);
    w.give(
        learners,
        AudienceSpec {
            places: vec![w.course],
            ..AudienceSpec::default()
        },
    )
    .await;
    assert_eq!(
        template_of(&w.home(&w.person, w.person_scope).await),
        Some(learners),
        "any role in a place"
    );
    let implicit = w
        .customise
        .set_audiences(
            &w.admin,
            learners,
            AudienceSpec {
                roles: vec![RoleAudience {
                    role: w.roles["guest"],
                    within: None,
                }],
                ..AudienceSpec::default()
            },
        )
        .await
        .unwrap_err();
    assert_eq!(implicit.code(), "customise.audience_implicit");
    let shown = w.customise.template(&w.admin, learners).await.unwrap();
    assert_eq!(
        shown.audiences.places.iter().map(|p| p.id).collect::<Vec<_>>(),
        vec![w.course.as_uuid()],
        "a refused audience leaves the one it had"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_page_is_previewed_as_a_person_and_a_personal_page_is_read_only_by_who_may() {
    let w = world().await;
    let c = &w.customise;
    let mut secret = clock(6);
    secret.permission = Some("customise.flag.manage".to_owned());
    let newcomers = w
        .template(w.campus, HOME, "newcomers", vec![clock(0), secret])
        .await;
    w.give_to(newcomers, &[&w.person]).await;
    let as_admin = w.home(&w.admin, w.person_scope).await;
    assert_eq!(columns(&as_admin), vec![0, 6]);
    let preview = c
        .layout_for(&w.admin, HOME, w.person_scope, Some(principal(&w.person)))
        .await
        .unwrap();
    assert_eq!(template_of(&preview), Some(newcomers));
    assert_eq!(columns(&preview), vec![0], "with the person's permissions");
    assert!(!preview.editable && preview.widgets.is_empty(), "read-only");
    let stranger = c
        .layout_for(&w.admin, HOME, w.person_scope, Some(principal(&w.other)))
        .await
        .unwrap_err();
    assert_eq!(stranger.code(), "customise.preview_person");
    let denied = c
        .layout_for(&w.nobody, HOME, w.person_scope, Some(principal(&w.person)))
        .await
        .unwrap_err();
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
    let course = c
        .layout_for(&w.admin, PAGE, w.course, Some(principal(&w.person)))
        .await
        .unwrap();
    assert!(!course.editable, "a page that is not personal previews as anyone");
    let foreign = c.layout(&w.other, HOME, w.person_scope).await.unwrap_err();
    assert_eq!(foreign.kind(), ErrorKind::PermissionDenied);
    assert_eq!(
        template_of(&w.home(&w.person, w.person_scope).await),
        Some(newcomers)
    );
    w.drop().await;
}

#[tokio::test]
async fn a_template_counts_what_it_reaches_and_applying_it_discards_own_arrangements_once() {
    let w = world().await;
    let c = &w.customise;
    c.set_layout(&w.admin, HOME, w.campus, vec![clock(0)], false)
        .await
        .unwrap();
    let everyone = w.template(w.campus, HOME, "everyone", vec![clock(6)]).await;
    w.give_to(everyone, &[&w.person, &w.other]).await;
    for (person, scope) in [(&w.person, w.person_scope), (&w.other, w.other_scope)] {
        c.set_layout(person, HOME, scope, vec![clock(3)], false)
            .await
            .unwrap();
    }
    let reach = c.reach(&w.admin, everyone).await.unwrap();
    assert_eq!((reach.reached, reach.own), (2, 2));
    let job = c.apply_template(&w.admin, everyone).await.unwrap();
    assert!(!job.is_nil());
    let admin = Some(principal(&w.admin).as_uuid());
    assert_eq!(c.run_apply(everyone, admin).await.unwrap(), 2);
    assert_eq!(c.reach(&w.admin, everyone).await.unwrap().own, 0);
    assert_eq!(
        c.run_apply(everyone, admin).await.unwrap(),
        0,
        "a retry does nothing twice"
    );
    assert_eq!(
        template_of(&w.home(&w.person, w.person_scope).await),
        Some(everyone)
    );
    assert_eq!(
        c.layout(&w.admin, HOME, w.campus).await.unwrap().origin,
        Origin::Scope {
            scope: w.campus,
            locked: false
        },
        "the layout of a scope in between is never discarded"
    );

    let science = w.template(w.category, PAGE, "science", vec![clock(6)]).await;
    w.give(
        science,
        AudienceSpec {
            places: vec![w.category],
            ..AudienceSpec::default()
        },
    )
    .await;
    c.set_layout(&w.admin, PAGE, w.category, vec![clock(0)], false)
        .await
        .unwrap();
    c.set_layout(&w.admin, PAGE, w.course, vec![clock(3)], false)
        .await
        .unwrap();
    let reach = c.reach(&w.admin, science).await.unwrap();
    assert_eq!((reach.reached, reach.own), (1, 1));
    assert_eq!(c.run_apply(science, admin).await.unwrap(), 1);
    assert_eq!(
        template_of(&c.layout(&w.admin, PAGE, w.course).await.unwrap()),
        Some(science)
    );
    assert_eq!(
        c.layout(&w.admin, PAGE, w.category).await.unwrap().origin,
        Origin::Scope {
            scope: w.category,
            locked: false
        }
    );
    w.drop().await;
}

#[tokio::test]
async fn a_template_starts_as_a_page_belongs_to_a_scope_that_gathers_others_and_is_listed_below() {
    let w = world().await;
    let c = &w.customise;
    c.set_layout(&w.admin, HOME, w.campus, vec![clock(0)], false)
        .await
        .unwrap();
    let named = |code: &str, from: Option<ScopeId>| NewTemplate {
        page_kind: HOME.to_owned(),
        code: code.to_owned(),
        labels: BTreeMap::from([
            ("en".to_owned(), "Home".to_owned()),
            ("es".to_owned(), "Inicio".to_owned()),
        ]),
        from,
        locked: false,
    };
    let copied = c
        .create_template(&w.admin, w.campus, named("copied", Some(w.campus)))
        .await
        .unwrap();
    assert_eq!(copied.summary.labels["es"], "Inicio");
    let layout = c.template_layout(&w.admin, copied.summary.id).await.unwrap();
    assert_eq!(
        columns(&layout),
        vec![0],
        "it starts as the page of the scope it copies"
    );
    assert!(layout.editable && layout.lockable);
    let taken = c
        .create_template(&w.admin, w.campus, named("copied", None))
        .await
        .unwrap_err();
    assert_eq!(taken.code(), "customise.template_code_taken");
    for scope in [w.category, w.course] {
        let refused = c
            .create_template(&w.admin, scope, named("there", None))
            .await
            .unwrap_err();
        assert_eq!(refused.code(), "customise.template_scope");
    }
    let wrong = c
        .create_template(&w.admin, w.campus, named("Not A Code", None))
        .await
        .unwrap_err();
    assert_eq!(wrong.code(), "customise.template_invalid");
    let denied = c
        .create_template(&w.person, w.campus, named("mine", None))
        .await
        .unwrap_err();
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
    let own = w.template(w.category, PAGE, "science", Vec::new()).await;
    w.template(w.campus, PAGE, "campus", Vec::new()).await;
    let listed = c.templates(&w.admin, w.category, PAGE).await.unwrap();
    assert_eq!(
        listed
            .iter()
            .map(|t| (t.code.as_str(), t.inherited))
            .collect::<Vec<_>>(),
        vec![("science", false), ("campus", true)]
    );
    let renamed = c
        .update_template(
            &w.admin,
            own,
            (
                "biology",
                &BTreeMap::from([("en".to_owned(), "Biology".to_owned())]),
            ),
            listed[0].version,
        )
        .await
        .unwrap();
    assert_eq!(renamed.summary.code, "biology");
    let stale = c
        .update_template(
            &w.admin,
            own,
            (
                "botany",
                &BTreeMap::from([("en".to_owned(), "Botany".to_owned())]),
            ),
            listed[0].version,
        )
        .await
        .unwrap_err();
    assert_eq!(stale.code(), "customise.template_changed");
    c.delete_template(&w.admin, own).await.unwrap();
    assert_eq!(
        c.template(&w.admin, own).await.unwrap_err().kind(),
        ErrorKind::NotFound
    );
    w.drop().await;
}

#[tokio::test]
async fn a_layout_is_not_imported_below_a_template_that_locks_the_page() {
    let w = world().await;
    let c = &w.customise;
    let template = w.template(w.campus, PAGE, "imposed", Vec::new()).await;
    w.give(
        template,
        AudienceSpec {
            places: vec![w.course],
            ..AudienceSpec::default()
        },
    )
    .await;
    c.set_template_layout(&w.admin, template, Vec::new(), true)
        .await
        .unwrap();
    let mut package = kampus_customise::Package::empty();
    package.layouts =
        serde_json::from_value(serde_json::json!([{ "page_kind": PAGE, "placements": [] }])).unwrap();
    let refused = c.preview_import(&w.admin, w.course, package).await.unwrap_err();
    assert_eq!(refused.fields()[0].rule, "locked_above");
    w.drop().await;
}
