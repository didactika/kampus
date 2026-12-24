---
id: DEC-097
status: accepted
---

# DEC-097 An installed plugin lives in the database, and joins the modules of a campus that is running

- Date: 2026-12-24
- Context: DEC-096 says how a component is run. What is left is how it gets to a campus: who may bring it, what of it is kept and where, how it gets its tables, and how every process of the server runs it without being started again.
- Options considered:
  - The package in the store of files and its state in the database; a copy of the database alone comes back without its plugins, and each process needs the store to start.
  - A process that starts again after each change; simple, and it closes the campus to install a clock.
  - A message to every process when something changes; the pooler in front of the database shares its connections, so nobody can listen on one of them.
  - Everything in the database, and each process asking for what changed (chosen).
- Decision:
  - **A package is taken in two steps.** Uploading it checks everything about it and runs nothing; granting it repeats the digest of the package and the exact list of what it asks for, so nothing changes between what an administrator read and what they grant.
  - **Trust is a name with a key.** A campus keeps the public keys of the publishers it trusts; the key of a package has to be one of the publisher its manifest names. A name may have several keys, to change one without a gap. Packages nobody signed are refused unless every campus of the installation allows them (`plugins.allow_unsigned`), which is for whoever develops plugins.
  - **What was signed stays signed.** A plugin goes on with the publisher it came from, and never from signed to unsigned. Its id and its name stay its own after it is removed, and so does its publisher: nobody takes the place of one that was there, to find the values and the permissions the campus still has for it. A publisher that hands a plugin over gives its key too.
  - **The build goes first.** A release may bring a plugin with the name of one that was installed. The one of the release runs, the other runs no more, and the list of plugins says so in the same place, where what it kept can be removed. Until then its tables are neither read nor erased by anybody.
  - **One transaction.** The new steps of its tables, the grants, the version that takes the place of the one before and its state are kept together or not at all. A step per transaction could leave the tables of one version with the code of another.
  - **What changes once is told once.** One change of plugins at a time in the whole installation, by a lock of the transaction; a second one is told to try again.
  - **Every process looks for changes** each two seconds, by a number that grows with each change, and compiles only what changed. What a plugin declares joins the modules of the build in the lists the campus already reads (settings, permissions, events, jobs, widgets, personal data). When what plugins declare does not go in, the campus starts without them.
  - **Disabled is not removed.** While it is disabled its settings, its permissions and its personal data stay with the campus and can be exported and erased; its events wait for it. An installed plugin declares no type of activity today, so it has no part in the copy, the reset or the export of a course module; once one may, the module it is projected to while it is disabled leaves those hooks out, so a disabled plugin never stops what a course does.
  - **It prepares what it needs once**: after it is installed or upgraded, or the first time it is enabled after that, working for nobody. When that fails it is recorded and tried again the next time it is enabled.
  - **Too many failures disable it**: five in a row in one process. What the plugin itself refuses is not a failure. Whoever manages plugins is told, and a new version runs again without being enabled by hand.
  - **An account that may be missing is taken out; one that may not takes its row.** So erasing a person does not delete what others wrote.
- Consequences:
  - A copy of the database is a copy of the campus with its plugins; a component of 10 MiB is a row, read only when it is loaded.
  - For two seconds a process may still run the version before, over tables that already have what the new one adds: that is why steps only add.
  - A person who can make a plugin fail can have it disabled. It is told, it loses nothing, and it is the lesser harm.
- Affected artifacts: `crates/plugins`, `crates/server`, the [plugins domain model](../../00-domain-model/plugins.md), its [data model](../../03-design/data-model/plugins.md), its [API](../../03-design/api/plugins.openapi.yaml), the [threat model](../../03-design/sdk/threat-model.md).
- Refines: DEC-067, DEC-096.
