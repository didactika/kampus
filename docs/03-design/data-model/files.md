---
id: DATA-FILES
status: accepted
origin: requirements
sourceOfTruth: model
---

# Data model: files

PostgreSQL schema `files`, owned by `kampus-files`, following DEC-014, DEC-021, DEC-022 and DEC-026. Rules refer to the [files domain model](../../00-domain-model/files.md). Names are logical; physically the schema carries the installation prefix, `kmp_files` by default (DEC-039).

![Files schema](./files.svg)

## Tables

| Table | Columns | Constraints and indexes |
| --- | --- | --- |
| `blob` | `id`, `hash` bytea, `size` bigint, `media_type` (read from the content when it was first stored; each file keeps its own), `storage_key` (`sha256/…` in the storage port), `ref_count` integer, `scan_status` (`unscanned`, `pending`, `clean`, `infected`, `failed`), `created_at` | `UNIQUE` (`hash`) (RN-126); `CHECK` `ref_count` >= 0; `clean` once a scanner found nothing, `unscanned` without a scanner; infected content is never stored |
| `area` | `code` PK, `module`, `summary`, `max_size` bigint, `allowed_types` jsonb (exact types or families such as `image/*`), `upload_permission`, `retired_at` | Synchronised from module declarations (DEC-015) |
| `file` | `id`, `blob_id` FK → `blob` (`RESTRICT`), `area_code` FK → `area` (`RESTRICT`), `scope_id` FK → `access.scope` (`CASCADE`, the scope it was uploaded for), `name`, `media_type`, `size`, `uploader` (soft: outlives the account), `attached`, `created_at` | Owned through the owning module's link table (`<module>.<entity>_file`, with foreign keys and `CASCADE` from the owner, RN-127); until `attached`, only its uploader reads it; index on `blob_id` and (`attached`, `created_at`) for the purge |
| `upload` | `id`, `area_code` FK → `area` (`CASCADE`), `scope_id` FK → `access.scope` (`CASCADE`), `uploader`, `name`, `declared_type` (a hint only, RN-130), `max_size`, `media_type` (read from the content it was sent), `received_bytes` (how far the content got), `total_bytes` (the size of the whole, once known), `stored_bytes` (all it stored, content sent again included), `blob_id` FK → `blob` (`CASCADE`, once the content arrived whole), `file_id` FK → `file` (`CASCADE`, once completed), `expires_at` (one hour, or an hour from the last part, never beyond a day), `created_at` | Only its uploader sends to it; index on (`uploader`, `created_at`), which counts what a person has waiting; the purge job removes it after expiry, or a day later when it stored something |
| `upload_part` | `upload_id` FK → `upload` (`CASCADE`), `start`, `size`, `storage_key` (`incoming/…` in the storage port) (step 4) | PK (`upload_id`, `start`); the parts of content on its way, deleted once it is whole, refused or expired |
| `trash` | `blob_id` PK FK → `blob` (`CASCADE`), `since` | Content no file uses: new content waits here until a file uses it, and content whose last file is detached comes back; the purge job deletes it from storage after 7 days (RN-133) |
| `quota` | `scope_id` PK FK → `access.scope` (`CASCADE`), `limit_bytes` (none: no limit), `used_bytes` (step 2) | `CHECK` both >= 0; an attached file counts in every scope of its path, from its own up to the platform, in the transaction that attaches or detaches it; the check rides in the same `UPDATE`, so two attachments at once cannot both pass a limit (RN-134) |
| `principal_quota` | `principal_id` PK FK → `access.principal` (`CASCADE`), `limit_bytes`, `used_bytes` (step 2) | The same for the person who uploaded each file |
| `conversion` | `id`, `source_blob_id` FK → `blob` (`CASCADE`), `kind` (`thumbnail`), `state` (`queued`, `done`, `failed`), `result_blob_id` FK → `blob` (`RESTRICT`), `error`, `created_at` | `UNIQUE` (`source_blob_id`, `kind`): a conversion belongs to the content, so every file with it shares it; the job `files.convert` makes it the first time it is asked for and publishes `files.converted`; its result is content of its own, counted as one use, released when the source is deleted; a failure is kept and not retried (RN-135) |

Opening an upload checks that the file would fit every quota it would count in, and refuses it with `files.quota_exceeded`; files nobody attached never count, since they are removed within a day. With a scanner configured (`KAMPUS_SCAN_URL`), every upload is scanned before it is kept and infected content is refused with `files.infected`; without one, blobs stay `unscanned`. Thumbnails decode within limits (12 000 pixels a side, 256 MB), so a crafted image cannot exhaust a worker; the original is never changed. `kampus-server copy-storage <url>` copies every blob to another store, verifying each by its hash, before the operator switches `KAMPUS_STORAGE_URL` (RN-136).

Whoever deletes a scope releases its files first, in the same transaction (`Files::detach_within_in`): the cascade that removes the rows counts nothing. The deletion of a course does. The purge, every hour, deletes expired uploads, files nobody attached and files whose owner is gone (a record deleted by a cascade, such as a conversation with its course group, takes its link and leaves the file, which the `owner` its area declares tells), puts in the trash the content whose count says it is used although no file nor conversion uses it, and deletes from the store the content past its time there. Each file and each content is locked and looked at again before it goes, so one attached or uploaded again meanwhile stays, and content leaves the store before the change commits, so an upload of the same content waits and stores it anew.

The content of an upload is read as it arrives, only for the person who opened it and no further than the size it was opened with. What does not fit in one part of 4 MB is kept part by part in the store, so a connection that fails, or a sender silent for a minute, loses at most its last part. `GET /uploads/{id}` says how far it got (`received_bytes`) and a `PUT` with `Content-Range: bytes <start>-<last>/<size>` goes on from there; one that starts elsewhere is refused with `files.upload_offset`, and one without the header starts over. Once the whole content is there its parts are put together and it goes through the same checks as content that arrived at once. A sender who left before the answer completes the upload as usual, and the checks are made then.

A person has only so much waiting at a time (`files.too_many_pending`): 200 files and 2 GB, unless the platform or the campus sets `files.pending_files` and `files.pending_megabytes`, and two files of the largest size of an area always fit. An open upload counts for the size it was opened with, one that stored content for everything it stored, and both until the file is attached or a day passes, so sending without end never fills the store.

Content is stored before the database knows it. Every week `files.sweep` lists the store: content older than a day that no row knows is given one in the trash, from which the purge deletes it as any other, and parts older than two days are deleted. The store on the local disk writes each blob under `.incoming` and moves it into place once complete; when it opens it deletes what a process that stopped halfway left there more than a day ago. The store on the network answers within limits (10 seconds about a blob, two minutes for a transfer) and an operation that fails for a passing reason is tried twice more.

Links to files and to their conversions last five minutes (RN-131). When the store signs links at its public address (`KAMPUS_STORAGE_PUBLIC_URL`) and the content cannot run (raster images, PDF, audio, video and plain text), the link is one the store signs, answered with the media type of the blob, an inline disposition with the name of the file and private caching for the life of the link, so browsers read it from the store directly. Everything else, and every file when the store signs no links, is read through `/api/v1/files/content/{id}`, behind a signature of the file and the expiry, with `nosniff`, a sandboxing content security policy and an attachment for active content, headers a store cannot set (RN-132). It is read from the store as the reader takes it, 2 MB at a time, and `Range` asks for a part of it (`206`, or `416` for one it does not have), so a video starts at once and a download goes on where it stopped; its `ETag` is the file, whose content never changes.

## Anti-patterns avoided (DEC-014)

| Avoided | How |
| --- | --- |
| A file row addressed by context, component, area and item id (polymorphic) | Files owned through the owner module's link table |
| Reference count computed by a query after the delete | Count maintained in the same transaction |
| Each component checking permissions in its own callback | One rule: readable when the owner is readable (RN-128) |
| Tokens that never expire for file access | Signed URLs of a few minutes for one file |
| Upload paths with different checks | One upload pipeline for every client |
