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

//! The services of the modules, built once per process and shared by their routes through the
//! [`ServiceContext`]: each module reads the services it needs by type.

use std::sync::Arc;

use kampus_access::Access;
use kampus_common::{Clock, Result, SystemClock};
use kampus_courses::Courses;
use kampus_customise::Customise;
use kampus_db::Database;
use kampus_enrol::{Enrol, Participation};
use kampus_files::Files;
use kampus_identity::http::HttpSettings;
use kampus_identity::{Courier, Identity, PasswordCost, PasswordHasher, SecretKey, SettingsPolicies};
use kampus_module::{Module, Modules, ServiceContext};
use kampus_notify::ports::transport::{LogTransport, MailTransport, PushTransport, Transport};
use kampus_plugins::Declarer;
use kampus_settings::Settings;
use kampus_tasks::Tasks;
use kampus_users::Users;

use crate::wiring::audiences::GroupAudiences;
use crate::wiring::courier::MailCourier;
use crate::wiring::letterhead::CampusLetterhead;
use crate::wiring::modules::Declarations;
use crate::wiring::ports::Ports;
use crate::wiring::registry::MODULES;

/// What the services of a process are built from.
pub struct Parts {
    /// The database of the installation.
    pub db: Database,
    /// The public address of the site.
    pub site_url: String,
    /// The public address of the web client, which mail leads to; that of the site when not set.
    pub client_url: Option<String>,
    /// The key that seals what identity reads back.
    pub secret_key: SecretKey,
    /// Delivers the notices of identity when there is no mail server.
    pub courier: Arc<dyn Courier>,
    /// Where "now" comes from.
    pub clock: Arc<dyn Clock>,
    /// The cost of new password hashes; the recommended one when absent.
    pub password_cost: Option<PasswordCost>,
    /// The cache of the process, in front of the shared one when there is one.
    pub cache: Arc<dyn kampus_cache::Cache>,
    /// Where files keep their content; none in a process that does not open storage.
    pub storage: Option<Arc<dyn kampus_storage::Storage>>,
    /// The malware scanner uploads go through; none to keep them unscanned.
    pub scanner: Option<Arc<dyn kampus_scan::Scanner>>,
    /// The mail server of the email channel; none to write mail to the log.
    pub mailer: Option<Arc<dyn kampus_mail::Mailer>>,
    /// The push services of the push channel; none to write push notifications to the log.
    pub pusher: Option<Arc<dyn kampus_push::Pusher>>,
}

impl Parts {
    /// The parts of a process with its ports and the system clock.
    #[must_use]
    pub fn new(
        db: Database,
        ports: &Ports,
        site_url: String,
        secret_key: SecretKey,
        courier: Arc<dyn Courier>,
    ) -> Self {
        Self {
            db,
            site_url,
            client_url: None,
            secret_key,
            courier,
            clock: Arc::new(SystemClock),
            password_cost: None,
            cache: ports.cache.clone(),
            storage: ports.storage.clone(),
            scanner: ports.scanner.clone(),
            mailer: ports.mailer.clone(),
            pusher: ports.pusher.clone(),
        }
    }
}

/// The services of a process.
#[derive(Debug, Clone)]
pub struct Services {
    /// Access.
    pub access: Access,
    /// Identity, which also authenticates every request.
    pub identity: Identity,
    /// The modules of the campus, those of the build and those installed on it.
    pub modules: Modules,
    /// What every module's routes read.
    pub context: ServiceContext,
}

/// Customisation for the modules of the build, which knows who owns the scopes of people from their accounts, and
/// whose page templates reach the groups of courses and users through an adapter bound once they are built.
/// Courses keeps a copy of customisation, as the routes do: every copy shares the adapter, which is given back to be
/// bound.
fn customise(
    db: &Database,
    access: &Access,
    identity: &Identity,
    files: &Files,
    modules: &Modules,
) -> (Customise, GroupAudiences) {
    let audiences = GroupAudiences::new(access.clone());
    let customise = Customise::new(db.clone(), access.clone())
        .with_modules(modules.clone())
        .with_owners(Arc::new(super::owners::AccountScopes(identity.clone())))
        .with_audiences(Arc::new(audiences.clone()))
        .with_files(files.clone());
    (customise, audiences)
}

/// The transports notifications leave by: the mailer and the pusher of the build, or the log without them.
fn transports(
    mailer: Option<Arc<dyn kampus_mail::Mailer>>,
    letterhead: &Arc<CampusLetterhead>,
    pusher: Option<Arc<dyn kampus_push::Pusher>>,
) -> (Arc<dyn Transport>, Arc<dyn Transport>) {
    let email: Arc<dyn Transport> = match mailer {
        Some(mailer) => Arc::new(MailTransport::new(mailer).with_letterhead(letterhead.clone())),
        None => Arc::new(LogTransport),
    };
    let push: Arc<dyn Transport> = match pusher {
        Some(pusher) => Arc::new(PushTransport::new(pusher)),
        None => Arc::new(LogTransport),
    };
    (email, push)
}

/// Identity, with the courier of its notices when there is a mail server: they wait for it in the queue. Without one
/// they go to the courier of the parts.
fn identity(parts: &Parts, access: &Access, settings: &Settings) -> (Identity, Option<MailCourier>) {
    let post = parts.mailer.clone().map(MailCourier::new);
    let courier: Arc<dyn Courier> = match &post {
        Some(post) => Arc::new(post.clone()),
        None => parts.courier.clone(),
    };
    let mut identity = Identity::new(
        parts.db.clone(),
        access.clone(),
        parts.clock.clone(),
        Arc::new(SettingsPolicies::new(settings.clone())),
        courier,
        parts.secret_key.clone(),
    );
    if let Some(cost) = parts.password_cost {
        identity = identity.with_password_cost(cost);
    }
    if post.is_some() {
        identity = identity.with_queue(Tasks::new(parts.db.clone()));
    }
    (identity, post)
}

impl Services {
    /// Builds the services of the modules of this build: those the core composes together, and then those each module
    /// registers itself, in dependency order, so a plugin finds every service of the core.
    ///
    /// # Errors
    ///
    /// The error of a module that cannot build its services.
    pub fn build(parts: Parts) -> Result<Self> {
        let modules = Modules::new(MODULES);
        let declarer: Arc<dyn Declarer> = Arc::new(Declarations(parts.db.clone()));
        let access = Access::new(parts.db.clone(), parts.clock.clone());
        let settings = Settings::new(parts.db.clone(), access.clone());
        let api_url = format!(
            "{}{}",
            parts.site_url.trim_end_matches('/'),
            crate::http::API_PREFIX
        );
        let files = Files::new(
            parts.db.clone(),
            access.clone(),
            parts.storage.clone(),
            parts.secret_key.derive("files.links"),
            api_url.clone(),
        )
        .with_modules(modules.clone())
        .with_scanner(parts.scanner.clone());
        let (identity, post) = identity(&parts, &access, &settings);
        let (customise, audiences) = customise(&parts.db, &access, &identity, &files, &modules);
        let preferences = MODULES
            .iter()
            .flat_map(|m| m.preferences.iter().copied())
            .collect();
        let users = Users::new(parts.db.clone(), access.clone(), identity.clone(), preferences)
            .with_files(files.clone());
        let letterhead = Arc::new(CampusLetterhead::new(
            settings.clone(),
            customise.clone(),
            files.clone(),
            parts.client_url.as_deref().unwrap_or(&parts.site_url),
        ));
        if let Some(post) = &post {
            post.bind(users.clone(), letterhead.clone());
        }
        let courses = Courses::new(
            parts.db.clone(),
            access.clone(),
            parts.clock.clone(),
            Arc::new(Participation::new(parts.db.clone(), parts.clock.clone())),
        )
        .with_customise(customise.clone())
        .with_files(files.clone());
        audiences.bind(users.clone(), courses.clone());
        let learning = Learning::build(&parts.db, &access, &courses, &files, (&users, &modules));
        let (email, push) = transports(parts.mailer.clone(), &letterhead, parts.pusher.clone());
        let notify = kampus_notify::Notify::new(parts.db.clone())
            .with_transports(email, push)
            .with_courses(courses.clone())
            .with_files(files.clone())
            .with_people(users.clone(), identity.clone())
            .with_modules(MODULES)
            .with_letterhead(letterhead);
        let privacy = kampus_privacy::Privacy::new(parts.db.clone(), access.clone())
            .with_modules(modules.clone())
            .with_users(users.clone())
            .with_files(files.clone());
        let hasher = PasswordHasher::new(parts.password_cost.unwrap_or_default());
        let context = ServiceContext::default()
            .with(parts.db.clone())
            .with(parts.clock.clone())
            .with(parts.cache.clone());
        let enrol = Enrol::new(
            parts.db,
            access.clone(),
            courses.clone(),
            users.clone(),
            parts.clock,
            hasher,
        )
        .with_gate(Arc::new(kampus_progress::PrerequisiteGate::new(
            learning.progress.clone(),
        )));
        let context = context
            .with(access.clone())
            .with(identity.clone())
            .with(users)
            .with(courses)
            .with(enrol)
            .with(settings)
            .with(customise)
            .with(files)
            .with(learning.activities)
            .with(learning.records)
            .with(learning.progress)
            .with(notify)
            .with(privacy)
            .with(modules.clone())
            .with(declarer)
            .with(HttpSettings {
                api_url,
                site_url: parts.site_url,
                client_url: parts.client_url,
            });
        Ok(Self {
            access,
            identity,
            modules,
            context: register(MODULES, context)?,
        })
    }

    /// The routes of every module of the build.
    pub fn routes(&self) -> axum::Router {
        routes(MODULES, &self.context)
    }
}

/// The routes some modules declare, each under the name of its module, so the routes of two modules never meet
/// whatever they add. Without services in the context they can be described, and answer nothing.
pub fn routes(modules: &[&Module], context: &ServiceContext) -> axum::Router {
    modules
        .iter()
        .fold(axum::Router::new(), |router, module| match module.routes {
            Some(routes) => router.nest(&format!("/{}", module.name), routes(context)),
            None => router,
        })
}

/// The services of a context with those the modules register themselves, in their order.
///
/// # Errors
///
/// The error of a module that cannot build its services, with its name.
pub fn register(modules: &[&Module], context: ServiceContext) -> Result<ServiceContext> {
    modules
        .iter()
        .filter_map(|module| module.services.map(|services| (module.name, services)))
        .try_fold(context, |context, (name, services)| {
            services(context).map_err(|error| error.with_param("module", name))
        })
}

/// The modules that build on courses: course modules and the grades and progress around them.
struct Learning {
    /// Course modules.
    activities: kampus_activities::Activities,
    /// Grades.
    records: kampus_records::Records,
    /// What people have done.
    progress: kampus_progress::Progress,
}

impl Learning {
    /// Builds them on the services they need.
    fn build(
        db: &Database,
        access: &Access,
        courses: &Courses,
        files: &Files,
        (users, modules): (&Users, &Modules),
    ) -> Self {
        let activities =
            kampus_activities::Activities::new(db.clone(), access.clone(), courses.clone(), files.clone())
                .with_modules(modules.clone());
        let records = kampus_records::Records::new(
            db.clone(),
            access.clone(),
            courses.clone(),
            activities.clone(),
            users.clone(),
        );
        let progress = kampus_progress::Progress::new(
            db.clone(),
            access.clone(),
            courses.clone(),
            activities.clone(),
            records.clone(),
            users.clone(),
        )
        .with_modules(modules.clone());
        Self {
            activities,
            records,
            progress,
        }
    }
}
