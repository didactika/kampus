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

//! The letterhead of a campus: its name, the primary colour of its theme and its logo, on every mail it sends. What a
//! campus looks like is kept for a minute, so a batch of mail reads it once.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use kampus_access::ScopeId;
use kampus_common::Result;
use kampus_customise::Customise;
use kampus_customise::service::brand::BrandKind;
use kampus_customise::settings::customise::{DEFAULT_LANGUAGE, PRODUCT};
use kampus_files::Files;
use kampus_mail::layout::{Brand, DEFAULT_COLOUR, LOGO, page};
use kampus_mail::{Action, Letterhead, Mail, Picture};
use kampus_module::strings::{FALLBACK, Strings};
use kampus_settings::Settings;

/// How long what a campus looks like is kept.
const KEPT: Duration = Duration::from_secs(60);

/// The largest logo a mail carries; the name of the campus stands for a larger one.
const LARGEST_LOGO: usize = 256 * 1024;

/// The images mail programs show.
const SHOWN: &[&str] = &["image/png", "image/jpeg", "image/gif"];

/// The texts of every mail, by language.
const TEXTS: &[(&str, &str)] = &[("en", include_str!("en.json")), ("es", include_str!("es.json"))];

/// What a campus looks like in its mail.
#[derive(Debug, Clone)]
struct Look {
    /// Its name.
    name: String,
    /// Its colour.
    colour: String,
    /// Its logo, when it has one mail programs show.
    logo: Option<Picture>,
}

/// Dresses mail with the brand of its campus.
pub struct CampusLetterhead {
    /// The language a campus speaks.
    settings: Settings,
    /// Its name, its theme and its brand.
    customise: Customise,
    /// The content of its logo.
    files: Files,
    /// The address of the web client.
    client: String,
    /// The texts of every mail.
    texts: Strings,
    /// The looks read lately, by campus.
    looks: Mutex<BTreeMap<Option<uuid::Uuid>, (Instant, Look)>>,
}

impl std::fmt::Debug for CampusLetterhead {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CampusLetterhead")
            .field("client", &self.client)
            .finish_non_exhaustive()
    }
}

impl CampusLetterhead {
    /// The letterhead of the campuses of an installation, whose mail leads to the address of its web client.
    #[must_use]
    pub fn new(settings: Settings, customise: Customise, files: Files, client: &str) -> Self {
        Self {
            settings,
            customise,
            files,
            client: client.trim_end_matches('/').to_owned(),
            texts: Strings::from_files(TEXTS),
            looks: Mutex::new(BTreeMap::new()),
        }
    }

    /// The address of the web client.
    #[must_use]
    pub fn client(&self) -> &str {
        &self.client
    }

    /// Reads what a campus looks like.
    async fn read(&self, campus: ScopeId) -> Result<Look> {
        let theme = self.customise.theme(campus).await?;
        let mut logo = None;
        for asset in self.customise.brand(campus).await? {
            if asset.kind != BrandKind::Logo {
                continue;
            }
            let (file, content) = self.files.content_for_module(asset.file).await?;
            if SHOWN.contains(&file.media_type.as_str()) && content.len() <= LARGEST_LOGO {
                logo = Some(Picture {
                    name: LOGO.to_owned(),
                    media_type: file.media_type,
                    content: content.to_vec(),
                });
            }
        }
        Ok(Look {
            name: self.customise.name(campus).await?,
            colour: theme
                .light
                .0
                .get("primary")
                .cloned()
                .unwrap_or_else(|| DEFAULT_COLOUR.to_owned()),
            logo,
        })
    }

    /// What a campus looks like, read again after a while; the product when it cannot be read.
    async fn look(&self, campus: Option<uuid::Uuid>) -> Look {
        let recent = self
            .looks
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(&campus)
            .filter(|(at, _)| at.elapsed() < KEPT)
            .map(|(_, look)| look.clone());
        if let Some(look) = recent {
            return look;
        }
        let product = || Look {
            name: PRODUCT.to_owned(),
            colour: DEFAULT_COLOUR.to_owned(),
            logo: None,
        };
        let look = match campus {
            None => product(),
            Some(id) => match self.read(ScopeId::from_uuid(id)).await {
                Ok(look) => look,
                Err(error) => {
                    tracing::warn!(campus = %id, code = error.code(), "the brand of a mail could not be read");
                    return product();
                }
            },
        };
        let mut looks = self
            .looks
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        looks.retain(|_, (at, _)| at.elapsed() < KEPT);
        looks.insert(campus, (Instant::now(), look.clone()));
        look
    }
}

#[async_trait]
impl Letterhead for CampusLetterhead {
    async fn language(&self, campus: Option<uuid::Uuid>) -> String {
        let chosen = match campus {
            Some(id) => self
                .settings
                .resolve(DEFAULT_LANGUAGE, ScopeId::from_uuid(id))
                .await
                .ok()
                .and_then(|found| found.value.as_str().map(str::to_owned)),
            None => None,
        };
        chosen.unwrap_or_else(|| FALLBACK.to_owned())
    }

    async fn dress(
        &self,
        campus: Option<uuid::Uuid>,
        language: &str,
        mail: Mail,
        action: Option<Action>,
    ) -> Mail {
        let look = self.look(campus).await;
        let say = |key: &str| self.texts.text(language, key).unwrap_or_default().to_owned();
        let action = action.unwrap_or_else(|| Action {
            label: say("open"),
            url: self.client.clone(),
        });
        let brand = Brand {
            foot: say("foot")
                .replace("{name}", &look.name)
                .replace("{address}", &self.client),
            logo: look.logo.as_ref().map(|logo| format!("cid:{}", logo.name)),
            name: look.name,
            colour: look.colour,
        };
        let html = page(&brand, language, mail.subject(), mail.text(), Some(&action));
        mail.with_page(html, look.logo.into_iter().collect())
    }
}
