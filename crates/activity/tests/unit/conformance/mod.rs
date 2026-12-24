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
//! The rules of an activity plugin, checked on plugins that keep them and on plugins that break them.

use kampus_activity::conformance::problems;
use kampus_activity::{ActivityKind, ActivitySetting, ActivityTypeDeclaration, ValueKind};
use kampus_module::{Module, ProgressRuleDeclaration};

mod life;
mod settings;

/// A setting of a type.
const QUESTION: ActivitySetting = ActivitySetting {
    key: "question",
    kind: ValueKind::Text {
        max: 200,
        default: "",
    },
};

/// A type of activity with some settings.
pub(crate) const fn poll(
    code: &'static str,
    settings: &'static [ActivitySetting],
) -> ActivityTypeDeclaration {
    ActivityTypeDeclaration {
        code,
        kind: ActivityKind::Activity,
        summary: "A question with one answer",
        icon: "ballot",
        features: &["copy"],
        settings,
        ..ActivityTypeDeclaration::EMPTY
    }
}

/// A plugin with some types.
pub(crate) fn plugin(activity_types: &'static [ActivityTypeDeclaration]) -> Module {
    Module {
        name: "activity_poll",
        manifest: kampus_common::manifest!(),
        summary: "A poll",
        activity_types,
        ..Module::EMPTY
    }
}

#[test]
fn a_plugin_with_one_type_named_as_itself_keeps_the_rules() {
    assert_eq!(
        problems(&plugin(const { &[poll("activity_poll", &[QUESTION])] })),
        Vec::<String>::new()
    );
}

#[test]
fn a_plugin_breaks_the_rules_with_no_type_two_another_name_a_setting_twice_or_no_icon() {
    for types in [
        &[][..],
        const { &[poll("activity_poll", &[]), poll("activity_poll", &[])] },
        const { &[poll("activity_quiz", &[])] },
        const { &[poll("activity_poll", &[QUESTION, QUESTION])] },
        const {
            &[ActivityTypeDeclaration {
                icon: "",
                ..poll("activity_poll", &[])
            }]
        },
    ] {
        assert_eq!(problems(&plugin(types)).len(), 1, "{types:?}");
    }
}

#[test]
fn a_rule_of_progress_is_of_the_type_of_its_plugin() {
    let broken = Module {
        progress_rules: &[ProgressRuleDeclaration {
            code: "activity_poll.answered",
            activity_type: "activities.page",
            summary: "The person answered",
        }],
        ..plugin(const { &[poll("activity_poll", &[])] })
    };
    assert_eq!(problems(&broken).len(), 1);
}
