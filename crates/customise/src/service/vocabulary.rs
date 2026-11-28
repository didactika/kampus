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

//! What rules can be written with: the events that trigger them, with the fields they carry, and the actions
//! the modules of the build declare, with their parameters.

use kampus_module::StoredKind;
use serde::Serialize;

use crate::Customise;

/// An event a rule can be triggered by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct RuleTrigger {
    /// The event type.
    pub code: String,
    /// What it tells.
    pub summary: String,
    /// The fields its payload carries, which conditions compare.
    pub fields: Vec<String>,
}

/// A parameter of an action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct RuleActionParameter {
    /// Its key.
    pub key: String,
    /// Its type and bounds, to build its field.
    pub kind: StoredKind,
    /// Whether a rule must give it.
    pub required: bool,
}

/// An action a rule can take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct RuleActionInfo {
    /// Its code.
    pub code: String,
    /// What it does.
    pub summary: String,
    /// Its parameters.
    pub params: Vec<RuleActionParameter>,
    /// The fields the trigger must carry for it.
    pub needs: Vec<String>,
}

/// A kind of entity custom fields can be added to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct FieldKindInfo {
    /// Its code, such as `courses.course`.
    pub code: String,
    /// What it is.
    pub summary: String,
}

/// The vocabulary of rules in this build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct RuleVocabulary {
    /// The events, by code.
    pub triggers: Vec<RuleTrigger>,
    /// The actions, by code.
    pub actions: Vec<RuleActionInfo>,
}

impl Customise {
    /// The kinds of entity the modules of the build let custom fields be added to, by code.
    #[must_use]
    pub fn field_kinds(&self) -> Vec<FieldKindInfo> {
        let mut kinds: Vec<FieldKindInfo> = self
            .modules
            .iter()
            .flat_map(|m| m.field_kinds.iter())
            .map(|k| FieldKindInfo {
                code: k.code.to_owned(),
                summary: k.summary.to_owned(),
            })
            .collect();
        kinds.sort_by(|a, b| a.code.cmp(&b.code));
        kinds
    }

    /// The events and actions rules are written with in this build.
    #[must_use]
    pub fn rule_vocabulary(&self) -> RuleVocabulary {
        let mut triggers: Vec<RuleTrigger> = self
            .modules
            .iter()
            .flat_map(|m| m.events.iter())
            .map(|e| RuleTrigger {
                code: e.code.to_owned(),
                summary: e.summary.to_owned(),
                fields: e.fields.iter().map(|&f| f.to_owned()).collect(),
            })
            .collect();
        triggers.sort_by(|a, b| a.code.cmp(&b.code));
        let mut actions: Vec<RuleActionInfo> = self
            .modules
            .iter()
            .flat_map(|m| m.rule_actions.iter())
            .map(|a| RuleActionInfo {
                code: a.code.to_owned(),
                summary: a.summary.to_owned(),
                params: a
                    .params
                    .iter()
                    .map(|p| RuleActionParameter {
                        key: p.key.to_owned(),
                        kind: StoredKind::from(p.kind),
                        required: p.required,
                    })
                    .collect(),
                needs: a.needs.iter().map(|&n| n.to_owned()).collect(),
            })
            .collect();
        actions.sort_by(|a, b| a.code.cmp(&b.code));
        RuleVocabulary { triggers, actions }
    }
}
