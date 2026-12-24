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
// @package   kampus-activity-link
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The service of this plugin: what a person finds in a link, and the frame of the one seen inside the page.

pub(crate) mod address;
pub(crate) mod sites;

use std::sync::Arc;

use kampus_access::{Access, Actor};
use kampus_activities::permissions::MODULE_MANAGE;
use kampus_activities::{Activities, Module, ModuleId};
use kampus_common::{Error, Result};
use kampus_identity::http::HttpSettings;
use kampus_module::ServiceContext;
use kampus_settings::Settings;

use crate::module::NAME;
use crate::settings::activities::{ADDRESS, OPENS};
use crate::settings::campus::EMBED_SITES;
use crate::{Link, Opens};

/// The links of the courses.
#[derive(Debug, Clone)]
pub struct Links {
    /// Activities, which has the links.
    activities: Activities,
    /// Access, which tells who builds the course.
    access: Access,
    /// Settings, which has the sites a campus allows.
    settings: Settings,
    /// The hosts of the campus itself, which no link shows inside.
    own: Arc<[String]>,
}

/// Registers the service of this plugin.
///
/// # Errors
///
/// `internal` when a service it needs is missing.
pub fn register(context: ServiceContext) -> Result<ServiceContext> {
    let addresses: HttpSettings = context.service()?;
    let own = [Some(addresses.site_url), addresses.client_url];
    let links = Links {
        activities: context.service()?,
        access: context.service()?,
        settings: context.service()?,
        own: own
            .iter()
            .flatten()
            .filter_map(|address| sites::host(address))
            .collect(),
    };
    Ok(context.with(links))
}

/// A setting of a link, as text.
fn setting<'m>(module: &'m Module, key: &str) -> &'m str {
    module
        .settings
        .get(key)
        .and_then(|v| v.as_str())
        .unwrap_or_default()
}

impl Links {
    /// A link as the actor finds it.
    ///
    /// # Errors
    ///
    /// `not_found` when they do not see it, `permission_denied` when they may not open it yet.
    pub async fn link(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<Link> {
        let module = self.activities.opened(actor, id, NAME, services).await?.module;
        let address = address::safe(setting(&module, ADDRESS));
        let site = address.as_ref().and_then(|url| url.host_str()).map(str::to_owned);
        let chosen = match setting(&module, OPENS) {
            "inside" => Opens::Inside,
            "same_tab" => Opens::SameTab,
            _ => Opens::NewTab,
        };
        let refused = chosen == Opens::Inside
            && !match &address {
                Some(url) => {
                    let allowed = self.settings.resolve(EMBED_SITES, module.scope).await?.value;
                    sites::shows(allowed.as_str().unwrap_or_default(), &self.own, url)
                }
                None => false,
            };
        let tells = refused
            && !self
                .access
                .allowed_among(actor, MODULE_MANAGE, &[module.scope])
                .await?
                .is_empty();
        Ok(Link {
            address: address.map_or_default(String::from),
            site,
            opens: if refused { Opens::NewTab } else { chosen },
            refused: tells,
        })
    }

    /// The address a link shows inside the page, for whoever may open it.
    ///
    /// # Errors
    ///
    /// As [`Links::link`], and `not_found` for one that is not seen inside the page.
    pub async fn framed(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<url::Url> {
        let link = self.link(actor, id, services).await?;
        if link.opens != Opens::Inside {
            return Err(Error::not_found("activity_link.not_inside"));
        }
        address::safe(&link.address).ok_or_else(|| Error::not_found("activity_link.not_inside"))
    }
}
