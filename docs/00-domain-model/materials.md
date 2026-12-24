---
id: DOM-MATERIALS
status: accepted
origin: requirements
sourceOfTruth: model
---

# Materials: page, file, folder, link and label

What a course gives to read, without anything to hand in. The page and the file are the two types of `kampus-activities`; the folder (`activity_folder`), the link (`activity_link`) and the label (`activity_label`) are plugins of this repository. All of them are course modules, so everything of [activities](./activities.md) holds for them: place, visibility, conditions, permissions, copy, bin, export and progress. This document has only what is their own. Requirement RF-052; decisions DEC-092, DEC-094, DEC-099 to DEC-101.

![Materials domain model](./materials.svg)

## Entities

| Entity | Level | Definition | Key attributes |
| --- | --- | --- | --- |
| Page | 1 | A text with headings, tables, pictures, media and files, read in the page of the activity | content |
| File material | 1 | One file, shown in the page or only downloaded | file, description, how it is offered |
| Folder | 1 | Files kept together, in folders of any depth | description, whether its folders come open, whether it is offered whole |
| Folder entry | 2 | A file or a folder inside a folder, by its path | folder, path, file |
| Link | 1 | An address of another site, of mail or of a telephone | address, how it opens, description |
| Label | 1 | A text with pictures and media among the activities of a section, without a page of its own | content |

## Business rules

| ID | Rule |
| --- | --- |
| RN-244 | **Without a page of its own**: a type that says so (`inline`) is read in the content of the course, where its first setting of text with files is shown. Its address leads to its place in the course, it is not listed among the activities to open, and being opened is not one of its rules of progress. |
| RN-245 | A folder holds files and folders of any depth, 2,000 at most, each file of up to 100 MiB, in the quota of its course. Its files are read by whoever may open it, checked for each file each time, and changed by whoever has `activity_folder.files.manage` in it. |
| RN-246 | A name in a folder is one any system may keep: without `/ \ : * ? " < > \|` nor control characters, not `.` nor `..`, without a space at either end nor a full stop at the end, 255 bytes at most, and 1,000 characters for the whole path. The name of an uploaded file is made one of these. A path is used once in a folder: a file whose name is taken is numbered, and a folder or a change of name is refused. |
| RN-247 | The changes of one folder go one after another, each in one transaction. The folders a path names are made when they are not there; renaming, moving and deleting a folder does it to everything inside, and a folder never goes inside itself. A file is saved with the name it has in the folder. |
| RN-248 | A folder is downloaded whole, in a ZIP file with its folders, when its teacher offers it, it has files, and it does not weigh more than `activity_folder.archive_max_mb` (500 MB from the start; with 0 none is offered). It is written as it is sent, so it is never whole in the memory nor on the disk of the server. |
| RN-249 | The address of a link is one of `https`, `http`, `mailto` or `tel`, without a user or a password in it; one written without a scheme is of a site, with `https`. Any other is refused when it is written, and never given to anybody when it came in another way. |
| RN-250 | A site is shown inside the page of a link only when its teacher chooses it, its address is `https` and the campus names it in `activity_link.embed_sites`, by its name or by its parent after `*.`; the list is empty from the start and is changed with `activity_link.sites.manage`. The campus itself is never shown, even if the list names it: a page of the same site would get out of its frame. Otherwise the link opens in a new tab, and whoever builds the course reads why. The way to open it apart is always there. |
| RN-251 | A file is shown in the page when a browser can show it safely (pictures, sound, video and PDF) or only offered to download, as its teacher chooses. A file is never shown from an address of the campus in a way that it may run something as the campus. |

## Main flows

- **Keep the files of a folder** (UC-062): add, rename, move and delete them where they are read.
- **Read a folder, or take it whole** (UC-063).
- **Open a link of a course** (UC-064).
- **Choose the sites links may show inside a page** (UC-065).
- **Place a label**, or any of the others: it is adding an activity (UC-021).

## Lifecycles

A material has no state of its own: it lives as its course module does. A copy, and what is brought from an export, has files of its own. Starting one again changes nothing, but the progress people had on it goes.

## Customisation (DEC-008)

| What | Where |
| --- | --- |
| Sites shown inside a page, largest folder sent whole | Platform, campus |
| Names of the types | Terminology layer |

## Contracts

| Kind | Items |
| --- | --- |
| Service API | `Folders`: `folder`, `archive`, `add`, `move_entry`, `delete`. `Links`: `link`, `framed` |
| API | [materials.openapi.yaml](../03-design/api/materials.openapi.yaml); the settings of each are those of its course module |
| Permissions | `activity_folder.files.manage`, `activity_link.sites.manage` |
| Personal data | None: who uploaded a file is kept by [files](./files.md) |
| Data | [materials data model](../03-design/data-model/materials.md) |

## Open questions

| ID | Question | Blocks |
| --- | --- | --- |
| | None | |
