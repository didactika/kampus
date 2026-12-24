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
# @package   tools/kampus
# @copyright 2026 Didactika
# @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
# @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
# @since     0.1.0
#
# SPDX-License-Identifier: AGPL-3.0-or-later

FROM rust:1.100.0-slim AS build

WORKDIR /src
COPY Cargo.toml Cargo.lock version.toml ./
COPY crates crates
COPY samples samples
COPY tools tools
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p kampus-cli \
    && cp target/release/kampus /kampus

FROM rust:1.100.0-slim

ENV HOME=/tmp \
    CARGO_TARGET_DIR=/target \
    CARGO_INCREMENTAL=0

RUN rustup target add wasm32-unknown-unknown \
    && rustup component add rustfmt clippy

COPY --from=build /src /usr/local/src/kampus
COPY --from=build /kampus /usr/local/bin/kampus
COPY tools/kampus/image.toml /usr/local/cargo/config.toml

RUN mkdir /work \
    && cd /tmp \
    && kampus plugin new widget first \
    && kampus plugin test widget_first \
    && rm -rf widget_first /target/debug/deps/plugin-* /target/debug/widget_first* /target/wasm32-unknown-unknown/release/widget_first* \
    && chmod -R a+rwX /target /usr/local/cargo /work

ENV CARGO_NET_OFFLINE=true
WORKDIR /work
ENTRYPOINT ["kampus"]
