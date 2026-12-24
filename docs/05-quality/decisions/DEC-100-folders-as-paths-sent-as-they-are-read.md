---
id: DEC-100
status: accepted
---

# DEC-100 What is inside a folder is a path, and a folder is sent whole as it is read

- Date: 2026-12-24
- Context: A folder holds files in folders of any depth. It is read whole each time it is opened, by everybody in a course at once, changed by one person now and then, and downloaded whole.
- Options considered:
  - A row for each folder that names its parent. Moving one is a change of one row, but reading a tree, checking that a folder does not go inside itself and writing a ZIP need a recursive query.
  - A path in each row, unique in its folder (chosen). Reading is one query in order; moving a folder changes the rows inside, 2,000 at most, in one statement.
  - A ZIP made once and kept. Fast the second time, but it has to be made again with every change, takes the space of every folder twice, and has to be read by the same people as its files.
- Decision:
  - **Paths**, with names any system keeps, so what is downloaded is the same everywhere. The changes of a folder wait for each other.
  - **Limits.** 2,000 files and folders, and 500 MB to be offered whole, which a campus changes. A folder is material to read, not a store.
  - **The ZIP is a stream**: each file is read from the store and written to the answer, without compressing what is already compressed. Whoever leaves stops it.
  - **Files are read one by one** through `files`, which asks the folder each time, so a link that somebody passes on ends in minutes.
- Consequences: The size of the ZIP is not told before, so a browser shows no end of the download. Two people who move the same folder at once do it one after the other.
- Affected artifacts: `crates/activity/plugins/folder`, `kampus-files`, [materials](../../00-domain-model/materials.md), [data model](../../03-design/data-model/materials.md).
