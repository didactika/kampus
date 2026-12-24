---
id: UC-066
name: convertPlugin
title: Convert a plugin of another platform
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-066 Convert a plugin of another platform — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/convertPlugin/README.md) | [Analysis](../../../02-analysis/use-cases/convertPlugin/README.md) | [Design](../../../03-design/use-cases/convertPlugin/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/convertPlugin/README.md#tests) |

Design: [README](../../../03-design/use-cases/convertPlugin/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Commands | tool | `tools/moodle2kampus/src/main.rs` | yes |
| Source and PHP | reader | `tools/moodle2kampus/src/source`, `tools/moodle2kampus/src/php` | yes |
| Analysis and equivalences | service | `tools/moodle2kampus/src/analysis`, `tools/moodle2kampus/src/equivalence`, `tools/moodle2kampus/equivalences.toml` | yes |
| Translators and logic | service | `tools/moodle2kampus/src/translate`, `tools/moodle2kampus/src/logic` | yes |
| Writers and report | service | `tools/moodle2kampus/src/write`, `tools/moodle2kampus/src/report` | yes |
| Work | service | `tools/moodle2kampus/src/work` | yes |
| Suite | tool | `tools/moodle2kampus/src/suite` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| An analysis is read by people and by programs | Step 1 | `tools/moodle2kampus/tests/unit/cli.rs` | pass |
| What is not a plugin, is over the limits or leaves the package is refused | A1 | `tools/moodle2kampus/tests/unit/source.rs` | pass |
| A plugin inside another one is not part of it | A2 | `tools/moodle2kampus/tests/unit/source.rs` | pass |
| A conversion writes the plugin and its report, and never over another | Step 2, A3 | `tools/moodle2kampus/tests/unit/cli.rs` | pass |
| Each plugin is written as the crate that was kept | Step 2 | `tools/moodle2kampus/tests/unit/golden.rs` | pass |
| The manifest says who it is and asks only for what it uses | A4, RN-204 | `tools/moodle2kampus/tests/unit/installable.rs` | pass |
| Who decides reads what is ready, what is lost and what is left | Step 3 | `tools/moodle2kampus/tests/unit/report.rs` | pass |
| What answers may do, what is kept and what goes on waiting | Step 4, A5 | `tools/moodle2kampus/tests/unit/work.rs` | pass |
| Each converted plugin installs and leaves nothing behind | Step 2 | `tools/moodle2kampus/tests/converted/tests/integration/installed.rs` | pass |
