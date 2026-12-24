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
// @package   kampus-activities
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// -----------------------------------------------------------------------------//! Starting again: what people did in a course module goes, with their grades and their progress, and what teachers
//! prepared stays, exceptions included.

use kampus_access::Actor;
use kampus_common::{Error, Result};
use kampus_module::ServiceContext;

use super::lifecycle::Around;
use super::principal;
use crate::permissions::MODULE_MANAGE;
use crate::{Activities, Module, ModuleId, ModuleState};

impl Activities {
    /// Takes away what people did in a course module, in one transaction; needs `activities.module.manage` in it.
    ///
    /// # Errors
    ///
    /// `not_found`, `permission_denied`, `conflict` (`activities.module_in_bin`) for one in the recycle bin, and those
    /// of the modules that keep what people did.
    pub async fn reset_module(
        &self,
        actor: &Actor,
        id: ModuleId,
        services: &ServiceContext,
    ) -> Result<Module> {
        let mut tx = self.db.begin().await?;
        let module = self.stored_in(&mut tx, id, true).await?;
        self.access
            .require_in(&mut tx, actor, MODULE_MANAGE, module.scope)
            .await?;
        if module.state != ModuleState::Active {
            return Err(Error::conflict("activities.module_in_bin"));
        }
        let around = Around {
            course: self.courses.section_in(&mut tx, module.section).await?.course,
            before: None,
            actor: principal(actor),
            services,
        };
        self.tell_reset_in(&mut tx, &module, around).await?;
        self.publish_in(&mut tx, crate::events::MODULE_RESET, &module, principal(actor))
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(module)
    }
}
