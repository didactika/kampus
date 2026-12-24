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
// @package   kampus-plugins
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What plugins does when something happens: whoever manages plugins learns that one was disabled because it kept
//! failing.

use std::collections::BTreeSet;

use kampus_access::{Access, PrincipalId};
use kampus_common::Error;
use kampus_module::{EventRun, JobFuture, ListenerDeclaration};
use kampus_notify::Notify;
use serde_json::{Value, json};

use crate::Plugins;
use crate::events::FAILED;
use crate::permissions::MANAGE;
use crate::settings::notifications;

/// The listeners of this module.
pub const LISTENERS: &[ListenerDeclaration] = &[ListenerDeclaration {
    event: FAILED,
    name: "tell_managers",
    run: tell_managers,
}];

/// Tells whoever manages plugins that one was disabled because it kept failing.
fn tell_managers(run: EventRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        let component = run
            .event
            .payload
            .get("component")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::internal("plugins.event_unread"))?;
        let access = run.services.service::<Access>()?;
        let notify = run.services.service::<Notify>()?;
        let name = run
            .services
            .service::<Plugins>()?
            .loaded(component)
            .and_then(|p| p.text("en", &format!("{component}.name")).map(str::to_owned))
            .unwrap_or_else(|| component.to_owned());
        for manager in managers(&access).await? {
            notify
                .notify(
                    notifications::DISABLED,
                    manager,
                    json!({ "plugin": component, "name": name }),
                    Some(&run.event.id.to_string()),
                )
                .await?;
        }
        Ok(())
    })
}

/// The people who may manage the plugins of the installation: those who hold it in every campus.
async fn managers(access: &Access) -> kampus_common::Result<BTreeSet<PrincipalId>> {
    let campuses = access.campuses().await?;
    let mut scopes = campuses.clone();
    scopes.extend(access.platform().await?);
    let mut people = access.granted_at(&scopes).await?;
    for campus in campuses {
        let held = access.holding_among(&people, MANAGE, campus).await?;
        people.retain(|p| held.contains(p));
    }
    Ok(people.into_iter().collect())
}
