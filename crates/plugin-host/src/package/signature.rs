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
// @package   kampus-plugin-host
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The signature of a package: ed25519 over what the package holds, with the key of its publisher beside it. The key
//! says who signed; whether to trust them is of the campus, which keeps the keys of the publishers it knows.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use kampus_common::{Error, FieldError, Result};
use serde::{Deserialize, Serialize};

/// The signature in a package.
pub const SIGNATURE: &str = "signature.toml";

/// Who signed a package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    /// Their public key.
    pub key: [u8; 32],
    /// The signature.
    signature: [u8; 64],
}

/// The signature as its file writes it, in base 64.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    /// The public key.
    key: String,
    /// The signature.
    signature: String,
}

/// The error of a signature that is not of its package.
fn invalid() -> Error {
    Error::validation(
        "plugins.signature_invalid",
        vec![FieldError::new(SIGNATURE, "signature")],
    )
}

/// Some bytes in base 64, of an exact length.
fn bytes<const N: usize>(text: &str) -> Option<[u8; N]> {
    STANDARD.decode(text.trim()).ok()?.try_into().ok()
}

impl Signature {
    /// Reads a signature and checks that it is of what it says.
    pub(super) fn read(file: &[u8], statement: &[u8]) -> Result<Self> {
        let written: Written = std::str::from_utf8(file)
            .ok()
            .and_then(|text| toml::from_str(text).ok())
            .ok_or_else(invalid)?;
        let key: [u8; 32] = bytes(&written.key).ok_or_else(invalid)?;
        let signature: [u8; 64] = bytes(&written.signature).ok_or_else(invalid)?;
        VerifyingKey::from_bytes(&key)
            .and_then(|k| k.verify_strict(statement, &ed25519_dalek::Signature::from_bytes(&signature)))
            .map_err(|_| invalid())?;
        Ok(Self { key, signature })
    }

    /// The signature as its file writes it.
    pub(super) fn write(&self) -> String {
        format!(
            "key = \"{}\"\nsignature = \"{}\"\n",
            STANDARD.encode(self.key),
            STANDARD.encode(self.signature)
        )
    }
}

/// The key a publisher signs with. It is shown nowhere, not even when it is debugged.
pub struct PublisherKey(SigningKey);

impl std::fmt::Debug for PublisherKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PublisherKey")
    }
}

impl PublisherKey {
    /// Reads a key as [`generate_key`] writes it.
    ///
    /// # Errors
    ///
    /// `validation` (`plugins.key_invalid`) for anything else.
    pub fn read(text: &str) -> Result<Self> {
        bytes(text)
            .map(|secret| Self(SigningKey::from_bytes(&secret)))
            .ok_or_else(|| Error::validation("plugins.key_invalid", vec![FieldError::new("key", "key")]))
    }

    /// The public key a campus trusts, in base 64.
    #[must_use]
    pub fn public(&self) -> String {
        STANDARD.encode(self.0.verifying_key().to_bytes())
    }

    /// Signs what a package holds.
    pub(super) fn sign(&self, statement: &[u8]) -> Signature {
        Signature {
            key: self.0.verifying_key().to_bytes(),
            signature: self.0.sign(statement).to_bytes(),
        }
    }
}

/// A new key to sign with, in base 64: whoever has it publishes as its owner.
///
/// # Errors
///
/// `internal` when the system gives no random numbers.
pub fn generate_key() -> Result<String> {
    let mut secret = [0_u8; 32];
    getrandom::fill(&mut secret).map_err(|_| Error::internal("plugins.random"))?;
    Ok(STANDARD.encode(secret))
}
