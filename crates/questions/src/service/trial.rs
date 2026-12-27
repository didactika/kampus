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
// @package   kampus-questions
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Trying a question as a learner would see it, before or after it is kept. Nothing of it is written anywhere: it is not
//! an attempt of anybody.

use kampus_access::{Actor, ScopeId};
use kampus_common::Result;
use kampus_common::text::content;
use kampus_question::play;

use crate::{Questions, Trial, Tried};

/// Numbers that follow from a seed, the same each time: enough to mix some choices, and nothing to keep a secret with.
struct Drawn(u64);

impl Drawn {
    /// A number below a limit.
    fn below(&mut self, limit: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        let drawn = usize::try_from((mixed ^ (mixed >> 31)) >> 33).unwrap_or_default();
        drawn % limit.max(1)
    }
}

impl Questions {
    /// A question as a learner would see it and, with an answer, what they would be told. Needs to read the bank.
    ///
    /// # Errors
    ///
    /// Those of reading the bank, and `validation` for a definition its type does not accept, or
    /// (`questions.answer_invalid`) for an answer that does not fit.
    pub async fn try_question(&self, actor: &Actor, scope: ScopeId, trial: Trial) -> Result<Tried> {
        self.require_read(actor, scope).await?;
        let declared = self.type_of(&trial.kind)?;
        let definition = (declared.check)(trial.definition)?;
        let texts = (declared.texts)(&definition)?;
        let texts = texts.iter().map(|t| content::sanitise(&t.html)).collect();
        let definition = (declared.with_texts)(definition, texts)?;
        let mut drawn = Drawn(u64::from(trial.seed));
        let arrangement = play::arrange(declared, &definition, true, &mut |limit| drawn.below(limit))?;
        let parts = play::asked(declared, &definition, &arrangement)?;
        let Some(answer) = trial.answer else {
            return Ok(Tried {
                parts,
                graded: None,
                right: None,
            });
        };
        let answer = play::received(&parts, answer)?;
        Ok(Tried {
            graded: Some(play::graded(declared, &definition, &arrangement, &answer)?),
            right: play::right(declared, &definition, &arrangement)?,
            parts,
        })
    }
}
