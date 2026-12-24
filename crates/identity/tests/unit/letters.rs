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
// @package   kampus-identity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The letters of identity: every notice has its words in every language, and its link where it has one.

use kampus_identity::Notice;
use kampus_identity::support::letters::{languages, letter};

/// Every notice, with a secret that tells itself apart.
fn notices() -> Vec<Notice> {
    vec![
        Notice::ConfirmEmail { token: "T-1".into() },
        Notice::AlreadyRegistered,
        Notice::Invitation { token: "T-2".into() },
        Notice::PasswordChanged,
        Notice::Suspended,
        Notice::Recovery { token: "T-3".into() },
        Notice::EmailCode {
            code: "123456".into(),
        },
        Notice::RecoveryUsed,
        Notice::SecondFactorAdded,
        Notice::SecondFactorRemoved,
        Notice::SecondFactorsReset,
        Notice::IdentityLinked,
        Notice::IdentityUnlinked,
        Notice::ConfirmNewEmail { token: "T-4".into() },
        Notice::EmailChangeRequested,
    ]
}

#[test]
fn every_notice_is_written_in_every_language() {
    for language in languages() {
        for notice in notices() {
            let written = letter(&notice, language, "https://campus.example/");
            assert!(
                !written.subject.is_empty() && !written.text.is_empty(),
                "{} in {language}",
                notice.name()
            );
            assert!(
                !written.text.contains('{'),
                "{} in {language} keeps no gap",
                notice.name()
            );
        }
    }
}

#[test]
fn a_notice_with_a_link_leads_to_the_page_of_the_client_that_takes_its_token() {
    let site = "https://campus.example/";
    let links: Vec<Option<String>> = notices()
        .iter()
        .map(|n| letter(n, "en", site).action.map(|(_, link)| link))
        .collect();
    assert_eq!(
        links,
        [
            Some("https://campus.example/sign-up/confirm#token=T-1".to_owned()),
            Some("https://campus.example/sign-in".to_owned()),
            Some("https://campus.example/invitation#token=T-2".to_owned()),
            None,
            None,
            Some("https://campus.example/recovery/complete#token=T-3".to_owned()),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some("https://campus.example/email/confirm#token=T-4".to_owned()),
            None,
        ]
    );
    let invitation = letter(&Notice::Invitation { token: "T-2".into() }, "es", site);
    assert_eq!(invitation.subject, "Ha recibido una invitación");
    assert!(
        invitation
            .text
            .ends_with("https://campus.example/invitation#token=T-2"),
        "the text carries the link too, for a program that shows no page"
    );
    assert!(
        letter(
            &Notice::EmailCode {
                code: "123456".into()
            },
            "en",
            site
        )
        .text
        .contains("123456")
    );
}

#[test]
fn a_language_without_words_reads_the_english_ones() {
    let english = letter(&Notice::PasswordChanged, "en", "https://campus.example");
    assert_eq!(
        letter(&Notice::PasswordChanged, "fr", "https://campus.example"),
        english
    );
    assert_eq!(
        letter(&Notice::PasswordChanged, "es-MX", "https://campus.example").subject,
        "Se ha cambiado su contraseña"
    );
}
