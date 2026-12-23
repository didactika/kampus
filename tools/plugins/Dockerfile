# ------------------------------------------------------------------------------
#
#     _  __    _    __  __ ____  _   _ ____
#    | |/ /   / \  |  \/  |  _ \| | | / ___|
#    | ' /   / _ \ | |\/| | |_) | | | \___ \
#    | . \  / ___ \| |  | |  __/| |_| |___) |
#    |_|\_\/_/   \_\_|  |_|_|    \___/|____/
#
#    Knowledge Academic Modular Platform for Universal Study
#
# ------------------------------------------------------------------------------
#
# This file is part of Kampus - https://github.com/didactika/kampus
#
# Kampus is free software: you can redistribute it and/or modify it under the terms of the
# GNU Affero General Public License as published by the Free Software Foundation, either
# version 3 of the License, or (at your option) any later version.
#
# Kampus is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without
# even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License along with Kampus.
# If not, see <https://www.gnu.org/licenses/>.
#
# @package   tools/plugins
# @copyright 2026 Didactika
# @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
# @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
# @since     0.1.0
#
# SPDX-License-Identifier: AGPL-3.0-or-later
# ------------------------------------------------------------------------------

FROM node:24-slim AS node

FROM rust:1.100.0-slim
RUN apt-get update && apt-get install --yes --no-install-recommends ca-certificates git && rm -rf /var/lib/apt/lists/* \
  && git config --system --add safe.directory '*'
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm
WORKDIR /repo
ENTRYPOINT ["node", "tools/plugins/plugins.mjs"]
