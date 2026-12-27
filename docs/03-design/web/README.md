---
id: DESIGN-WEB
status: accepted
origin: requirements
sourceOfTruth: model
---

# Web client

The web client (`web/`) is a **Next.js** application in **React** and **TypeScript** (DEC-089). Its shell places the **UI modules** of every Kampus module and plugin into its **extension points** (DEC-004, DEC-074). It holds no business logic: everything comes from the API through a generated client (DEC-076). Its components come from `@kampus/ui`, a design system built on **MUI** and themed by Didactika's identity (DEC-013), which prevails over MUI's defaults. Requirement RF-008; RNF-003, RNF-010.

![UI modules and extension points](./ui-modules.svg)

## Packages

The client is one npm workspace at the root of the repository (`package.json`), so the shell, the shared packages and the UI module of every Kampus module build and test together:

| Package | Folder | Holds |
| --- | --- | --- |
| `@kampus/web` | `web/` | The Next.js application: the shell and the registry of UI modules |
| `@kampus/ui` | `web/ui/` | The design system: tokens, the MUI theme, components, patterns and icons |
| `@kampus/sdk` | `web/sdk/` | The types of every route and schema of the API, generated from `openapi.json`, the document the server serves; a server test fails when the API changes without it (`KAMPUS_UPDATE_OPENAPI=1` rewrites it, and `kampus-server openapi` prints it), and the build, the check and the tests of the client write the types again from it. Later, the UI module contract |
| `@kampus/<module>-ui` | `crates/<module>/web/` | The UI module of a Kampus module, next to its Rust crate, as a plugin ships both in one package (RN-204) |

`npm run check`, `npm test` and `npm run build` at the root run every package; CI runs them in the job *Web client*. Everything is TypeScript in strict mode; tests live in `tests/` of each package, never next to the code.

The end-to-end tests of the shell (`web/tests/e2e/`) drive a real browser against a running Kampus: they sign in once, walk the home, the catalogue, a course, the notifications and the account, and check every page against WCAG 2.2 AA with axe in the light and the dark scheme. They read the address and the account from the environment, never from the code: `KAMPUS_E2E_URL` (default `http://localhost:3100`), `KAMPUS_E2E_USER` and `KAMPUS_E2E_PASSWORD`; `npm run e2e -w @kampus/web` runs them, and the image `mcr.microsoft.com/playwright:v1.65.1-noble` has the browsers they need.

## Folder structure

Every package keeps one layout, so a module or a plugin looks the same as the shell from inside, and a new one starts from the same skeleton. Folders hold one concern each; a component is a folder named like it, with an `index.ts` that is its only entry.

```text
web/                                   @kampus/web, the Next.js application
  next.config.ts
  src/
    app/                               routing files of the App Router only: layout, page, error, not-found
      layout.tsx                       the document: language, direction, theme of the scope, providers
      (auth)/sign-in/page.tsx          pages without the frame of the campus
      (campus)/layout.tsx              the frame: app bar, navigation, the region of toasts
      (campus)/page.tsx                the dashboard
      (campus)/courses/[id]/layout.tsx the frame of a course, around every page of it
      (campus)/[...path]/page.tsx      the pages of UI modules, found in the registry
    features/<feature>/                the screens and parts of the shell itself (session, navigation, preferences)
    modules/                           the generated registry of UI modules and the extension points
    theme/                             the theme of the scope as an MUI theme, and the scheme of the person
    i18n/                              the strings of the shell per language, the gathered texts and formatters
    api/                               the API client set up for the server and for the browser
  tests/
    unit/
    e2e/                               Playwright, one file per use case
  ui/                                  @kampus/ui, the design system
    tokens/                            reference, system, light and dark tokens (W3C)
    src/
      theme/                           tokens and the roles of a scope turned into the MUI theme
      components/<Component>/          Didactika's components over MUI: <Component>.tsx and index.ts
      patterns/<Pattern>/              Didactika's patterns: list toolbar, filters, table, pager, selection bar, wizard, empty state
      icons/                           Material Symbols by name, the registry and its overrides
      tokens/                          reading the tokens, contrast
    tests/
  sdk/                                 @kampus/sdk, the generated API client and the UI module contract
crates/<module>/web/                   @kampus/<module>-ui, the UI module of a Kampus module or plugin
  kampus-ui.json                       the manifest: routes, contributions, strings, events
  src/
    index.ts                           the module: its routes and contributions, typed by @kampus/sdk
    routes/<route>/                    one folder per page of the module
    contributions/<point>/             widgets, menu items, tabs, actions, form sections, settings panels
    components/<Component>/            components private to the module
    strings/<language>.json            the texts of the module, one file per language, keys under its name
  tests/
```

A module uses the components and patterns of `@kampus/ui`, or MUI directly with the theme; it never sets a colour, a font or a radius of its own, and never restyles a component of the design system.

## Shell

![Shell](./shell.svg)

| Part | Responsibility |
| --- | --- |
| Router | The App Router of Next.js: the pages of the shell, and the routes UI modules declare (`/courses/:id`, `/admin/settings`…) through the registry; server-side rendering of the first page, client navigation afterwards |
| Layout engine | Renders the widgets of the resolved layout on the grid of the page kind, each in its rectangle and told its size (RN-216, DEC-090); a widget whose module is disabled or failing is skipped with a placeholder |
| Navigation | The menus of the campus from data (DEC-071), and the tabs of each place, both filtered by permissions: the frame of a course (`web/src/features/course/frame/`) is a layout around all its pages (DEC-093) |
| Absence | A page that does not exist, or that the person may not see, answers `404` with the frame around it. A page decides it before it sends anything, so no `loading` file stands above one that may be absent; a thin line under the bar tells that the next page is being read |
| Session | Signed-in account, current scope, language and time zone; reacts to revocation (DEC-031) |
| Theme | Turns the theme of the scope of the page into the MUI theme, in light and dark; the scheme of the person; direction from the language (RN-192) |
| Strings | Loads the messages of the language of the page (RN-191), with terms applied; speaks only the languages installed on the site: in the pages of a course the one it is given in, and else that of the profile, of the browser or the default of the campus. `proxy.ts` tells the server components the path of the page, by which `requestI18n` knows the course; what is around the page takes `frameI18n` |
| Help | Opens the help topic of the current screen and runs guided tours (DEC-077) |
| Error boundary | One per extension point: a failing UI module shows an error card and reports it, the rest of the page works |

The links sent by email open these pages of the shell, with their one-time token in the fragment, which browsers never send to a server nor put in the `Referer`; the page reads it once and takes it out of the address:

| Link | Page |
| --- | --- |
| Invitation | `/invitation#token=<token>` |
| Confirmation of a sign-up | `/sign-up/confirm#token=<token>` |
| Recovery | `/recovery/complete#token=<token>` |
| Confirmation of a new email | `/email/confirm#token=<token>`, confirmed with a button, so a mail scanner that opens it confirms nothing |

## UI module contract

A UI module is a React package with a `kampus-ui.json` manifest, written with `@kampus/ui`. Each Kampus module and each plugin ships at most one.

| Manifest section | Content |
| --- | --- |
| `module` | id (the module or plugin id), version, SDK range, entry file |
| `routes` | path, page kind, permission required to show it, help topic |
| `contributions` | widgets (with their sizes per page kind), menu items, page slots (tabs, panels, actions), form sections for other modules' forms, settings panels |
| `strings` | the message keys the module uses (checked against its declared messages) |
| `events` | client events it emits and listens to |

Rules:

| ID | Rule |
| --- | --- |
| UI-01 | UI modules are built into the client from a registry generated from the installed modules (`tools/repo-check --fix`); each page and contribution is loaded lazily, only when it is shown. |
| UI-02 | A contribution is shown only when its module is enabled in the scope (RN-209, RN-220) and the viewer holds its permission; the API remains the authority (DEC-017). |
| UI-03 | Extension points have typed props and events; a module never reaches into another module's DOM or state. |
| UI-04 | Every route and contribution declares a help topic (DEC-077); the build fails without it. |
| UI-05 | Every text is a message key (RN-187); every date, number and money value goes through the locale formatter (RN-192). |
| UI-06 | UI modules talk to the API only through the generated client; they never build URLs by hand. |

## Extension points

| Point | Where | Filled with |
| --- | --- | --- |
| `page:<page kind>` | the grid of every page kind (for example `page:courses.course`, `page:customise.dashboard`) | widgets |
| `menu:<menu kind>` | primary navigation, user menu, admin menu | menu items |
| `slot:<page kind>:tabs` | tabs of an entity page (activity, profile) | panels |
| `slot:<page kind>:actions` | action menus of entities | actions |
| `form:<form id>:sections` | forms of other modules (course settings, profile, enrolment method) | form sections with their own validation |
| `settings:<scope kind>` | settings pages | settings panels |
| `activity:<type>` | the view and editor of a course module | the activity type's pages (RN-075) |

## Design system

The look and behaviour of every screen, its principles (Didactika prevails, latest stable versions, scalable, dynamic, optimised, intuitive, accessible), its tokens, theme, components, patterns, icons and theming per scope are in the [Kampus design system](./design-system.md). How a person moves through the client, the tabs of each place and who sees each are in [the way through the client](./flow.md). Where the administration is, how it is organised and the kinds of page it is built from are in [the administration](./administration.md).

## Data and state

| Concern | Rule |
| --- | --- |
| API client | Generated from the OpenAPI document (RN-195); typed requests and problem details (DEC-018) |
| Caching | Per resource, revalidated with ETag; changes send `If-Match` and show conflicts to the person (DEC-026) |
| Reading on the server | A page reads what it shows in parallel (`serverApi`, or `optional` for a part the person may not see), and the same address is asked for once per request however many parts of the page need it |
| Reading in the browser | `useRead(address)`: the answer to an earlier question never shows under a later one; `useSettled` waits until the person stops typing |
| Changing | `useAction()`: whether it runs, what the API says of each field, the message at its end and reading the page again. The words of each failure are said once, in `explain`; a place adds only those of the failures it expects, by code. The same change of several goes through `each`, a few at a time, and says which failed |
| Forms over what the server keeps | `useDraft(saved)`: follows the server field by field without losing what the person is changing |
| Numbers with decimals | `DecimalField` (or `useDecimal`, for an input of another kind) shows a number with the decimal mark of the language of the page, takes a comma or a point and gives it as the API writes it; an input of the type `number` follows the language of the browser and is only for whole numbers |
| Asking again | `usePolling`: only while the page is in sight and connected, less often while it fails. The messages ask every ten seconds and the count of the bell every minute, until live updates replace them |
| The API through the client | The browser asks `/api/…` of the same origin; bodies pass as they arrive, so an upload of any size takes no memory of the server of the client |
| Repeated actions | Mutations carry an `Idempotency-Key`, so a double click never creates twice |
| Live updates | WebSocket subscription to the events the viewer may see, for notifications, messages and activity states |
| Offline | Out of scope for the first release (RF-117) |

## What has no screen

Every route of the API has a screen of the client, except those below. A new route either gets its screen or a line here.

| Routes | Why |
| --- | --- |
| `…/by-reference/{system}/{external_id}` of every module | They are for the systems that know a record by their own identifier. The client uses the identifiers of Kampus, and the identifiers other systems give a record are seen and changed on its page |
| `/activities/course-modules/{id}/references`, `/enrol/enrolments/{id}/references`, `/users/system-groups/{id}/references` | The integration that brought the record writes them; a person has no reason to change one by hand |
| `/progress/course-modules/{id}/type-rules` | The rules a type of activity brings of its own; no type of the core brings any |
| `/courses/categories/{id}/catalogue` with its settings and saved searches | The catalogue of the client is that of the campus, narrowed to a category by its filter. The catalogue of one category serves the sites that show only that category |
| `/users/me/preferences` | A module declares the preferences it keeps for a person, and none of the core declares any |
| `/progress/course-modules/{id}/states/{account}`, `/progress/courses/{id}/states/{account}`, `/progress/courses/{id}/course-progress`, `/records/courses/{id}/grades/{account}` | One person or one activity at a time, for integrations; the reports of the client read everyone at once |
| `/customise/imports/{id}`, `/records/exports/{id}`, `/files/content/{id}`, `/customise/scopes/{scope}/theme.css`, `/calendar/feed/{secret}`, `/identity/auth/oidc/{provider}/callback` | They are followed, not shown: the answer of another request leads to them, or a calendar, a browser or a provider asks for them |
| `/files/scopes/{scope}/quota` | The room of a campus is watched and set by who runs the platform |

## Quality

Playwright end-to-end tests per use case, automated accessibility scans on every page (axe) plus a manual audit per release (RNF-003), visual regression of the design system, and a budget for the JavaScript each page loads before it can be used (`web/bundle-budget.json`, checked in CI after the build with `npm run budget -w @kampus/web`; `-- --report` only tells the sizes). What is heavy and not needed at once, such as the rich editor, the editor of the grid or a code to scan, loads when it is shown (`next/dynamic`). Hooks and plain functions have unit tests (`web/tests/unit`), and the design system is tested in a real browser (`web/ui/tests`). Wireframes of each use case are in its requirements card.
