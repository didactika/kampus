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
// @package   web
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/**
 * The host API of the web client for plugins, in the browser: what a client component of a plugin may use. It never
 * reaches the server-only parts of the client, so a plugin's client component imports this and never
 * `@kampus/web/host`.
 *
 * - The API: `browserApi` asks it with the session of the person and answers a failure as an `ApiError`, whose words
 *   `explain` gives; `useRead` reads what shows after the page is drawn and `useAction` runs what a button does.
 * - Lists: `usePagedRead` shows one a page at a time, however long it is, `useAddress` keeps what is asked of it in the
 *   address and `useSettled` waits until who types stops; `@kampus/web/host/lists` says where its pages are read.
 *   `Failure` tells why something could not be read and asks for it again.
 * - New things: `identifier` names something new that others will point to.
 * - Texts: `Content` shows the text of a teacher, with the links of its files made for the reader, and `ContentEditor`
 *   writes it; `RichText` and `RichTextEditor` are for the text of anybody, without files inside.
 * - Forms: `DecimalField` takes a number as the language of the page writes it, and `decimalOf` reads one from a text,
 *   and `MomentField` a day and time in the time zone of the person;
 *   `useDraft` keeps what the person changes of what the server gave, `useLeaveGuard` asks before it is lost and
 *   `useGo` goes to another page once it is saved.
 * - Files: `UploadField` is where the person adds them, `uploadFile` sends one, `FileThumbnail` shows it small and
 *   `FileInPlace` in the page, when `shownAs` says that a browser can; `signedUrl` gives a link that reads it for a few
 *   minutes and `downloadUrl` one that saves it.
 * - Seeing as another role: `useViewing` says whether the person sees the page so, when nothing can be changed.
 * - Cards: `SideCard` is one of the side of a page, with its icon and its heading.
 * - The words of the campus for what its modules name: `useTerms`.
 * - The address of an activity and of the pages of its own: `activityHref`.
 */

export { activityHref } from "./activity";
export { decimalOf } from "../i18n/decimals";
export { useI18n } from "../i18n/I18nProvider";
export { EditableRichText, EditableText } from "../features/editor/EditInPlace";
export { RichText } from "../features/editor/RichText";
export { Content } from "../features/editor/Content";
export { ContentEditor, RichTextEditor } from "../features/editor/LazyRichTextEditor";
export { SettingControl, type SettingControlProps } from "../features/admin/settings/SettingControl";
export { identifier } from "../features/admin/settings/rows";
export { registerEditorExtension, type EditorButton, type EditorExtension } from "../features/editor/registry";
export { translated } from "../features/editor/translated";
export { DecimalField, type DecimalFieldProps } from "../features/shell/DecimalField";
export { MomentField, type MomentFieldProps } from "../features/shell/MomentField";
export { EmptyState } from "../features/shell/EmptyState";
export { ItemMenu, type ItemAction, type ItemMenuProps } from "../features/shell/ItemMenu";
export { FormDialog, type FormDialogProps } from "../features/shell/FormDialog";
export { useAction, type Action, type Ending } from "../features/shell/useAction";
export { useRead, useSettled, type Read } from "../features/shell/useRead";
export { Failure, type FailureProps } from "../features/shell/Failure";
export { useAddress } from "../features/lists/useAddress";
export { usePagedRead, type PagedRead, type Served } from "../features/lists/usePagedRead";
export { useDraft, type UseDraft } from "../features/shell/useDraft";
export { useGo } from "../features/shell/useGo";
export { useLeaveGuard } from "../features/shell/LeaveGuard";
export { usePolling } from "../features/shell/usePolling";
export { browserApi, versioned } from "../api/browser";
export { Cancelled, explain, fieldProblems, type Words } from "../api/explain";
export { ApiError, type ProblemField } from "../api/problem";
export { UploadField, type UploadFieldProps } from "../features/files/UploadField";
export { downloadUrl, signedUrl } from "../features/files/signed-url";
export { FileInPlace, shownAs, type Shown } from "../features/files/FileInPlace";
export { linksTo, type LinkedFile } from "../features/files/links";
export { FileThumbnail } from "../features/files/FileThumbnail";
export { sizeText, uploadFile, uploadWords, type Destination, type FileView, type Sending } from "../features/files/upload";
export { useViewing } from "../features/view-as/Viewing";
export { SideCard } from "../features/course/CourseCards";
export { CourseCard } from "../features/courses/CourseCard";
export { CourseProgress } from "../features/courses/CourseProgress";
export { useTerms } from "../features/terms/useTerms";
export type { TermForms, Terms } from "../features/terms/terms";
export { NotificationRow } from "../features/notifications/NotificationRow";
export { useUnread } from "../features/notifications/Unread";
