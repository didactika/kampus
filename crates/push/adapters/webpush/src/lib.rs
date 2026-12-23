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
// @package   kampus-push-webpush
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The push adapter for the push services of browsers (Web Push with VAPID): `webpush://` with the
//! `vapid_private_key` and `subject` options.

pub mod crypto;
mod store;

use kampus_common::adapter::{AdapterOption, OptionKind};
use kampus_push::Pusher;

pub use store::WebPush;

/// The registration of this adapter.
pub const ADAPTER: kampus_push::Adapter =
    kampus_push::Adapter::new(kampus_common::manifest!(), &["webpush"], |settings| {
        Box::pin(
            async move { Ok(std::sync::Arc::new(WebPush::open(&settings)?) as std::sync::Arc<dyn Pusher>) },
        )
    })
    .with_options(OPTIONS);

/// The options of this adapter.
const OPTIONS: &[AdapterOption] = &[
    AdapterOption::new(
        "vapid_private_key",
        OptionKind::Secret,
        "The VAPID key of the installation, from kampus-server push-key",
    )
    .required(),
    AdapterOption::new(
        "subject",
        OptionKind::Text,
        "Who push services contact: mailto: or https:",
    )
    .required(),
];
