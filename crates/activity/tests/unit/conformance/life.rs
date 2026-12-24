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

//! What a plugin keeps of its own, and what it does with it in the life of a course module.

use std::collections::HashMap;

use kampus_activity::conformance::problems;
use kampus_activity::{
    ACTIVITY_CONTRACT, ActivityTypeDeclaration, CourseModuleHooks, PeopleHooks, SummaryDeclaration, feature,
};
use kampus_db::Step;
use kampus_db::schema::{Change, Column, ForeignKey, OnDelete, Table, Type};
use kampus_module::{Module, PrivacyHandlerDeclaration, ProgressRuleDeclaration};
use serde_json::Value;

use super::{plugin, poll};

/// A foreign key of a table of answers.
const fn to(
    columns: &'static [&'static str],
    module: &'static str,
    table: &'static str,
    on_delete: OnDelete,
) -> ForeignKey {
    ForeignKey {
        columns,
        module: Some(module),
        table,
        references: &["id"],
        on_delete,
    }
}

/// The step that makes a table with some foreign keys.
const fn step(changes: &'static [Change]) -> Step {
    Step {
        sequence: 1,
        name: "answers",
        revert: &[],
        action: None,
        changes,
    }
}

/// A table of what each option is, which goes with its course module.
const OPTIONS: &[Step] = &[step(&[Change::CreateTable(Table {
    name: "option",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("module_id", Type::Uuid),
    ],
    primary_key: &["id"],
    foreign_keys: &[to(
        &["module_id"],
        "activities",
        "course_module",
        OnDelete::Cascade,
    )],
    ..Table::EMPTY
})])];

/// A table of what people answered.
const ANSWERS: &[Step] = &[step(&[Change::CreateTable(Table {
    name: "answer",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("module_id", Type::Uuid),
        Column::new("account_id", Type::Uuid),
    ],
    primary_key: &["id"],
    foreign_keys: &[
        to(&["module_id"], "activities", "course_module", OnDelete::Cascade),
        to(&["account_id"], "identity", "account", OnDelete::Cascade),
    ],
    ..Table::EMPTY
})])];

/// A table that would refuse to let its course module go.
const STAYING: &[Step] = &[step(&[Change::CreateTable(Table {
    name: "option",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("module_id", Type::Uuid),
    ],
    primary_key: &["id"],
    foreign_keys: &[to(
        &["module_id"],
        "activities",
        "course_module",
        OnDelete::Restrict,
    )],
    ..Table::EMPTY
})])];

/// The hooks of a type that keeps something.
const HOOKS: CourseModuleHooks = CourseModuleHooks {
    copied: Some(|_| Box::pin(async { Ok(()) })),
    reset: Some(|_| Box::pin(async { Ok(()) })),
    export: Some(|_| Box::pin(async { Ok(Value::Null) })),
    import: Some(|_| Box::pin(async { Ok(()) })),
    people: Some(PeopleHooks {
        export: |_| Box::pin(async { Err(kampus_common::Error::internal("never")) }),
        import: |_| Box::pin(async { Ok(()) }),
    }),
    ..CourseModuleHooks::NONE
};

/// A type with some hooks.
const fn keeping(hooks: CourseModuleHooks) -> ActivityTypeDeclaration {
    ActivityTypeDeclaration {
        hooks,
        ..poll("activity_poll", &[])
    }
}

/// What a person answered.
const PRIVACY: &[PrivacyHandlerDeclaration] = &[PrivacyHandlerDeclaration {
    code: "activity_poll.answers",
    purpose: "To count the answers",
    export: |_| Box::pin(async { Ok(Value::Null) }),
    erase: |_| Box::pin(async { Ok(Value::Null) }),
}];

#[test]
fn what_a_type_keeps_is_copied_taken_out_and_brought_in() {
    let whole = Module {
        steps: OPTIONS,
        ..plugin(const { &[keeping(HOOKS)] })
    };
    assert_eq!(problems(&whole), Vec::<String>::new());
    let nothing = Module {
        steps: OPTIONS,
        ..plugin(const { &[keeping(CourseModuleHooks::NONE)] })
    };
    assert_eq!(problems(&nothing).len(), 3, "{:?}", problems(&nothing));
}

#[test]
fn a_type_that_is_not_copied_needs_nothing_to_copy() {
    let once = Module {
        steps: OPTIONS,
        ..plugin(
            const {
                &[ActivityTypeDeclaration {
                    features: &[],
                    hooks: CourseModuleHooks {
                        copied: None,
                        ..HOOKS
                    },
                    ..poll("activity_poll", &[])
                }]
            },
        )
    };
    assert_eq!(problems(&once), Vec::<String>::new());
}

#[test]
fn what_people_did_starts_again_and_has_a_privacy_handler() {
    let whole = Module {
        steps: ANSWERS,
        privacy_handlers: PRIVACY,
        ..plugin(const { &[keeping(HOOKS)] })
    };
    assert_eq!(problems(&whole), Vec::<String>::new());
    let careless = Module {
        steps: ANSWERS,
        ..plugin(
            const {
                &[keeping(CourseModuleHooks {
                    reset: None,
                    people: None,
                    ..HOOKS
                })]
            },
        )
    };
    assert_eq!(problems(&careless).len(), 3, "{:?}", problems(&careless));
}

#[test]
fn what_people_did_is_never_copied() {
    let answers = Module {
        steps: ANSWERS,
        privacy_handlers: PRIVACY,
        ..plugin(
            const {
                &[keeping(CourseModuleHooks {
                    copied: None,
                    ..HOOKS
                })]
            },
        )
    };
    assert_eq!(problems(&answers), Vec::<String>::new());
}

#[test]
fn what_a_type_keeps_goes_with_its_course_module() {
    let staying = Module {
        steps: STAYING,
        ..plugin(const { &[keeping(HOOKS)] })
    };
    assert_eq!(problems(&staying).len(), 1);
}

#[test]
fn a_newer_contract_a_feature_nobody_knows_or_no_summary_breaks_the_rules() {
    for types in [
        const {
            &[ActivityTypeDeclaration {
                contract: ACTIVITY_CONTRACT + 1,
                ..poll("activity_poll", &[])
            }]
        },
        const {
            &[ActivityTypeDeclaration {
                features: &[feature::COPY, "flying"],
                ..poll("activity_poll", &[])
            }]
        },
        const {
            &[ActivityTypeDeclaration {
                summary: "",
                ..poll("activity_poll", &[])
            }]
        },
    ] {
        assert_eq!(problems(&plugin(types)).len(), 1, "{types:?}");
    }
}

#[test]
fn a_code_of_another_module_or_a_permission_nobody_declares_breaks_the_rules() {
    let foreign = Module {
        progress_rules: &[ProgressRuleDeclaration {
            code: "poll.answered",
            activity_type: "activity_poll",
            summary: "The person answered",
        }],
        ..plugin(const { &[poll("activity_poll", &[])] })
    };
    assert_eq!(problems(&foreign).len(), 1);
    let counting = plugin(
        const {
            &[ActivityTypeDeclaration {
                summarise: Some(SummaryDeclaration {
                    review: "activity_poll.answer.view",
                    read: |_| Box::pin(async { Ok(HashMap::new()) }),
                }),
                ..poll("activity_poll", &[])
            }]
        },
    );
    assert_eq!(problems(&counting).len(), 1);
}
