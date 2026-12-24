---
id: DATA-PLUGINS
status: accepted
origin: requirements
sourceOfTruth: model
---

# Data model: plugins

PostgreSQL schema `plugins`, owned by `kampus-plugins`, following DEC-014, DEC-021, DEC-022 and DEC-026. Rules refer to the [plugins domain model](../../00-domain-model/plugins.md). Names are logical; physically the schema carries the installation prefix, `kmp_plugins` by default (DEC-039).

![plugins schema](./plugins.svg)

## Tables

Types of plugin and capabilities are part of the contract, so they are code and not rows.

| Table | Columns | Constraints and indexes |
| --- | --- | --- |
| `publisher` | `id`, `name`, `key` bytea (ed25519, 32 bytes), `added_at` | `UNIQUE` (`key`); several keys may carry one name, so a publisher changes its key without a gap |
| `plugin` | `id` (reverse-domain text) PK, `component` (`<type>_<name>`), `type`, `publisher`, `signed`, `state` (`waiting`, `disabled`, `enabled`, `removed`), `reason` (`administrator`, `failures`; why it is disabled), `revision`, `installed_at`, `changed_at` | `UNIQUE` (`component`). A removed plugin keeps its row: its id and its name stay its own |
| `version` | `id`, `plugin_id` FK → `plugin` (`CASCADE`), `state` (`waiting`, `current`), `version`, `publisher`, `key` bytea (the one it was signed with; none when nobody signed it), `digest` bytea, `manifest` jsonb, `texts` jsonb, `icons` jsonb (shapes by name), `follows` (the version it took the place of), `greeted` (whether it prepared what it needs), `uploaded_at` | `UNIQUE` (`plugin_id`, `state`): one that runs and one that waits, at most |
| `package` | `version_id` PK FK → `version` (`CASCADE`), `component` bytea, `digest` bytea | The component, apart so that reading versions never reads it; its digest is checked again each time it is loaded |
| `grant` | `version_id` FK → `version` (`CASCADE`), `capability`, `granted_at` | PK (`version_id`, `capability`) |
| `migration` | `plugin_id` FK → `plugin` (`CASCADE`), `sequence`, `name`, `checksum` bytea, `applied_at` | PK (`plugin_id`, `sequence`): a step whose checksum changed is refused |
| `failure` | `id`, `plugin_id` FK → `plugin` (`CASCADE`), `version`, `during`, `kind` (`broken`, `computation`, `memory`, `time`, `calls`, `answer`), `detail`, `at` | Indexes (`plugin_id`, `id`) and (`at`); kept 30 days |
| `file` | `file_id` PK FK → `files.file` (`CASCADE`), `plugin_id` FK → `plugin` (`CASCADE`), `scope_id` FK → `access.scope` (`CASCADE`) | The files of a plugin, in the area `plugins.files`; index (`plugin_id`, `scope_id`, `file_id`) |

Who uploaded, granted or trusted something is in the activity log and not in these tables, which keep no personal data.

Everything of a package is kept in the database (DEC-097): a campus restored from a copy of it has its plugins, and every process reads them without the store of files.

The plugin's own tables live in a schema per plugin, named as the plugin in the campus (`kmp_local_register` by default, DEC-096), created and migrated by the host from the plugin's neutral schema (RN-206, DEC-065).

## Anti-patterns avoided (DEC-014)

| Avoided | How |
| --- | --- |
| Plugins writing to any table of the platform | Own schema only; everything else through host interfaces |
| Upgrade steps written as free code that can fail half-way | Forward-only migrations with checksums, all those of a version in the transaction that installs it |
| Plugin versions stored only as a number in a configuration table | Versions with digest, publisher and manifest |
