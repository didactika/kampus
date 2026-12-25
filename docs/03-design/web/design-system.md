---
id: DESIGN-SYSTEM
status: accepted
origin: requirements
sourceOfTruth: model
---

# Kampus design system

This document is the source of the design system until it gets its own documentation site, in a repository of its own, like Didactika's design system for its plugins.

How every screen of Kampus looks and behaves: in the shell, in the UI modules of Kampus modules and in plugins. It is implemented by `@kampus/ui` (`web/ui`) on React and MUI (DEC-089), with Didactika's identity (DEC-013), and themed per scope by configuration (RN-217).

## Principles

| Principle | What it means |
| --- | --- |
| Didactika prevails | Material Design and MUI are the base. Didactika's palette, typography, rules of meaning and patterns win wherever they differ |
| Latest stable versions | React, Next.js, MUI, Material Symbols and the tools follow their latest stable release; a version is pinned exactly and updated on purpose, never left behind |
| Scalable | One set of tokens, one theme, one set of components and patterns serves the shell, every module and every plugin; a new screen is made of what exists, and anything new is added here first |
| Dynamic | Colours, typefaces, size, corners, density, motion and scheme come from the theme of the scope at run time, with no code and no rebuild. Brand assets and icons follow in a later phase |
| Optimised | Pages are rendered on the server with their theme and data, so the first paint is complete. Components load only where they are used; icons are inline SVG with no icon font; fonts are served by Kampus itself |
| Intuitive | One meaning per element, the same everywhere; few choices per screen; every empty, loading and failed state says what is happening and what to do |
| Accessible | WCAG 2.2 AA in both schemes, checked in CI: contrast of every colour role, axe on every component, keyboard and screen-reader use |

## Layers

| Layer | Holds | Who changes it |
| --- | --- | --- |
| Reference tokens | Didactika's palettes: teal, slate, cyan and the colours of state (`web/ui/tokens/reference.tokens.json`) | Didactika |
| Colour roles | The roles of the light and the dark scheme (`light.tokens.json`, `dark.tokens.json`), which the server also grows from the seed colours of a scope | The theme of a scope |
| Theme | `createKampusTheme`: the roles and tokens of a scope as an MUI theme with CSS variables (`--k-palette-…`), and Didactika's look of every MUI component | Nobody per screen; the design system only |
| Components | Didactika's components over MUI, which fix meaning (`Button`, `TextField`, `ConfirmDialog`…) | The design system |
| Patterns | Compositions for recurring needs: page header, empty state, list toolbar, filters, table, pager, selection bar, wizard | The design system |
| Screens | Pages of the shell and of UI modules, made only of the layers above | Modules and plugins |

A screen never sets a colour, a font, a radius or a shadow of its own. It uses roles through the theme (`color="primary"`, `bgcolor: "primary.container"`, `var(--k-palette-surface-containerHigh)`), and components and patterns of the design system.

## Colour

| Role | Use |
| --- | --- |
| `primary` | What is chosen, active or the main action; links |
| `secondary` | Quieter actions and neutral badges |
| `accent` | Highlights and decoration (the tertiary role of Material) |
| `danger`, `success`, `warning`, `info` | Removes or fails; done or safe; needs attention; informs |
| `*-container`, `on-*-container` | Softer backgrounds of a colour and the text on them: tonal buttons, alerts, badges, selected rows |
| `brand`, `on-brand` | The app bar and the gradient of the brand |
| `surface`, `surface-container-lowest` to `-highest` | The page and the surfaces on it, from cards to dialogs |
| `on-surface`, `on-surface-variant`, `outline`, `outline-variant` | Text, quieter text, the edges of controls, dividers |
| `inverse-*`, `scrim`, `shadow` | Toasts and tooltips, the veil behind dialogs, tinted shadows |

In light, cards are white over a slate page; in dark, cards are one tone above the page. Each role keeps WCAG 2.2 AA contrast with the text on it, whatever the seeds of the scope.

## Typography

Inter, as Didactika's theme uses it, with its contextual alternates (`calt`, `cv11`, `ss03`). Headings are bold with tight tracking (−0.02em), buttons semibold, text with an open line height of 1.6. Sizes are in rem, so the font size of the theme scales everything.

| MUI variant | Use | Size / line |
| --- | --- | --- |
| `h1` | The title of a page | 2.25 rem / 1.15, bold |
| `h2`, `h3` | Sections of a page | 1.625 and 1.375 rem, bold |
| `h4` | Titles of cards and dialogs | 1.125 rem, bold |
| `subtitle1`, `subtitle2` | Labels of lists and fields | 1 and 0.875 rem, semibold |
| `body1`, `body2` | Text | 1 and 0.875 rem, line 1.6 |
| `caption`, `overline` | Notes; codes and small titles in capitals | 0.75 and 0.6875 rem |
| `button` | Buttons, sentence case | 0.875 rem, semibold |

## Shape, density and motion

| Aspect | Rule |
| --- | --- |
| Corners | From the radius of the theme (12 px by default), by name: `--k-shape-small`, two thirds (8 px), for buttons, fields and small controls; `--k-shape-borderRadius` for items of a list, menus and alerts; `--k-shape-large`, four thirds (16 px), for cards and whatever holds a list, a table or a panel; `--k-shape-extraLarge`, seven thirds, for dialogs; `--k-shape-full` for the chrome of a list (its search, Filters, order, view, page size, row actions and badges). A screen names one of them and never writes a number. Radius 0 makes everything square |
| Sizes | Every control is 36 px tall (32 px when compact); a large button 44 px; the chrome of a toolbar is all the same height, so no element of it is bigger than the rest |
| Gradient | The main action, the bar of the brand, the active tab and progress carry the gradient of the primary colour towards information; a soft wash of it marks what the pointer is on |
| Focus | One ring for everything that takes focus: 3 px of the primary colour at 30% |
| Density | `comfortable` (40 px controls, 48 px fields) or `compact` (32 px controls and small MUI sizes) |
| Elevation | Shadows tinted with the primary colour: a fine contact shadow and a wide soft one. Cards have a hairline and the lowest level; menus and popovers float higher; dialogs highest. The main action rises a pixel with a shadow of its colour on hover |
| Motion | Short and purposeful: buttons narrow their corners while pressed with a spring; dialogs and toasts enter with emphasis. Reduced motion, from the theme or the system, removes it |

## Components

| Component | Meaning and rule |
| --- | --- |
| `Button` | `filled` is the main action of an area, and there is one per area; `tonal` and `elevated` are important actions beside it; `outlined` is an ordinary action (the default); `text` is the least. `tone="danger"` removes or stops and always goes through `ConfirmDialog`; `tone="success"` starts a process. `busy` while its action runs, so it is never pressed twice. An icon goes before the text |
| `ButtonGroup` | Buttons that belong together; `connected` makes them one control (a view switch, a segmented choice) |
| `TextField`, `SelectField`, `MultiSelectField` | The label is always above the field and never covers its value; the hint and the error sit under it and are tied to it; the error of the server shows until the person types. What is written while the page is still loading is kept |
| `ConfirmDialog` | Asks before removing or stopping: the title asks, the body says what stays and what is lost, the confirm button takes the tone of the action. When something has to be done before, the body names it and the confirm button is disabled (`ready`) |
| `VisuallyHidden` | Text that is read out and not shown, for what the page tells by its place or its colour alone |
| `StatusBadge` | A state or a count, tinted with the colour of its state |
| `Loading` | The loading indicator, for short waits; long or measurable waits use MUI's progress |
| `ToastProvider`, `useToast` | The result of an asynchronous action, at the foot of the page, read out without moving focus; errors are announced at once |
| `Icon` | An icon by name; decorative unless labelled |
| MUI components | Used directly when the design system has no component of its own (cards, lists, tables, tabs, menus, drawers); the theme gives them Didactika's look |

## Icons

Icons are Material Symbols in the rounded style, by name, as inline SVG in the colour of the text. They live in a registry, where the design system and each UI module define the icons they use. One meaning has one icon everywhere:

| Icon | Meaning |
| --- | --- |
| `delete` | Removes; always in the danger tone |
| `edit` | Changes |
| `visibility`, `visibility_off` | Shows or hides; never "view" |
| `info` | Opens the details of something that cannot be changed any more |
| `history` | Opens the versions |

A theme overrides any icon by name with the address of an image, drawn as a mask in the colour of the text, so it follows the theme and runs nothing. The icons of the design system are generated into `src/icons/symbols.generated.ts` by `npm run icons -w @kampus/ui`.

## Patterns

| Pattern | Rule |
| --- | --- |
| Frame | The bar of the brand with the main navigation and, at its end, flat actions of one style: the notifications (a bell with the count of the unread), the help of the screen (an icon that opens its guide in the handbook, in the language of the reader, when the installation sets `KAMPUS_HELP_URL`), the appearance and the account, whose menu holds the language of the person (kept in their profile, so every device speaks it). On a narrow window the navigation, the help and the appearance fold into a drawer, and the bar keeps the bell and the account; a link skips to the content. The navigation is the main menu of the campus (`customise.main`), with its submenus; Home, Courses and Notifications until the campus sets one. The foot of every page holds the brand with what the campus is, columns with the places of the campus, the account of the person (and the administration for whoever administers), the footer menu of the campus (`customise.footer`: its policies, its contact) and the handbook, and a bar with the year, the version of the platform and the language in use. An item of a menu says its label in the language of the reader when it has one, else the label it was written with |
| Seen as another role | Whoever may (`access.view_as`) sees a course from the menu of its tabs or a category from its page in the administration as one of the roles they are allowed, and a course from the row of a participant with the role that row gives, whose dialog says that nothing of the participant is shown. While it lasts, a bar in the colour of a warning stays under the bar of the brand on every page, wherever the page is scrolled: the place, the role, that nothing can be changed, when it ends and the way to leave; and that the role does not see the place, when it does not. It ends by leaving, when its time runs out and on going to a page of something else (a course is its pages; a category, the catalogue and its courses; the campus, everything), and the person is told. Every tab of the browser shows the same |
| Administration | In the main bar for whoever administers something; its name, a search always at hand and `NavTabs` above the page open; each tab is a page of links in groups. Its organisation and its four kinds of page (list, item, form, settings) are in [the administration](./administration.md) |
| Home | A page of widgets on a grid (`customise.dashboard`) that each person arranges for themselves, starting from the arrangement of their campus. The default home is the welcome and the latest notifications side by side, and the catalogue across the page under them. A widget shows as it fits its size: the welcome is the greeting alone when short and adds the figures of the person when taller; the latest notifications and the catalogue keep their heading and their pager, and only their list scrolls |
| Sign-in | Two halves: the brand of the campus with what Kampus offers and a glimpse of the product, and the form, with the password that can be shown. On a narrow window the brand becomes a band above the form. Every page before signing in (recovering the access, activating an account, confirming an email) uses the same frame, one task per page, and ends with what happened and the way back to the sign-in. A second factor is a second step of the same form, with the methods of the account side by side (authenticator app, code by email, recovery code). Whoever must have one and has none sets up an authenticator app in that step, with its QR code and its key, and saves the recovery codes before going on. A wrong code of a factor the account has, or a long wait, ends the sign-in: the person is back in the form, told why, with their name written |
| New password | The password and its copy, both of which can be shown, with the rules under the field. No blank characters and two equal copies are checked as the person types; the other rules of the campus, when sent, each in its own words under the field. A page never asks twice for a password the person just typed: a change that needs a recent sign-in raises the session with the current password of the form |
| Sensitive changes | A change the API keeps for a recent sign-in (a second factor, the recovery codes, the email) asks for the password once in a dialog and then runs; closing the dialog gives the change up. What is shown only once, such as recovery codes, comes in a dialog that offers to copy and download it and closes only when the person says they saved it |
| Lists to choose from | Never the list of the browser: `SelectField` and `PillSelect` open a list of the design system, with a mark and the container colour on the option chosen, the keyboard moving through it and typing ahead. From 11 options the list gets a search at its top. Options may carry a group, and the options of a group are listed together under its name. When there are too many options to send, such as the courses of a campus, `onSearch` says what is typed and the page gives the options that answer it; what was chosen before stays. To choose several, `MultiSelectField` shows those chosen as chips in the field, in the order they were chosen, each taken away with its cross or with Backspace; its list always has a search and stays open while options are chosen. In a form a hidden input carries each value. A list opens right under its control, aligned to its start, never over it; one at the foot of a page, such as the size of a pager, opens above it. A control keeps its size whatever is chosen: a short list is as wide as its longest option, and every variant of a button has the same border |
| Messages | The result of an action is a toast at the bottom right: a soft wash of the colour of what it tells (success, error, warning, information) over the paper, with a hairline of that colour, its icon in that colour on a light round, the text in the colour of the page, a close button before it and a thin line with the time it has left. It reads the same in light and in dark, never as a dark block. It leaves by itself after five seconds (an error after half as long again) and waits while the pointer or the focus is on it. Up to three stack; an error is read out at once, the rest politely |
| Unsaved changes | A form being changed never moves its content to make room for its controls: a bar floats at the foot of the page, in the colours of the theme, while something is pending, offering to discard or save it. Leaving with changes pending asks first, in the browser when the tab closes and in a dialog when a link is followed |
| Locked widgets | A campus or a category may lock a widget for the levels below it (Lock for the levels below, in the bar of the widget): every page below shows it as placed there, pinned, with its settings, and there it has a lock that says a level above placed it, no actions, and cannot be dragged, resized or edited. A course, a section and the home of a person lock nothing, since nothing below them arranges the same page |
| Editing in place | While a page is arranged, the texts a widget declares as editable (the heading of the welcome, the heading and the text of a text widget) are written on the widget itself, in its own typography: a dashed line marks them under the pointer, and while one is written the actions of the widget step aside. A rich text is written in the rich editor, whose toolbar shows above it while it has the focus. A text that takes one value per language shows, above it, the language it is written in: a list of every installed language, searched by name or code, with a mark on those that have text, since a campus may install a hundred. A language with no text of its own starts from the text it reads now. A text that may not be empty says so and keeps its last value. Other settings open in a dialog with one language for all its texts, by its title; a field says what is wrong once it was touched or when the person applies, and the dialog stays open until every field is right. A text widget is as tall as its text |
| Rich editor | One editor for every rich text, on Tiptap, in the format of user content (bold, italic, underline, strike, lists, quotes, links); its toolbar uses the icons of the design system and asks for a link in its own field, never a browser prompt. Modules and plugins add buttons and kinds of content with `registerEditorExtension`; what they write is kept only within the format the server sanitises |
| Edit mode | A page that can be arranged (the home, a course) offers a switch, Edit mode, in the bar, to whoever may arrange it; the mode stays on for the session. The page is a grid of twelve columns and rows of a typed height, and each widget a rectangle of cells within the sizes it declares (DEC-090). A widget with an editor of its own, as the content of a course, shows it in its place, and is then dragged only by the bar that names it. Turning the mode on changes the page as little as it can: the widgets show exactly as they read, at the same heights, with nothing added around them, and only a quiet line appears above them, *Widgets of this page*, with Add widget and Restore the original widgets. A widget under the pointer or selected is outlined along its own shape, and a small bar floating over its corner names it and holds its actions: Pin its position, its settings, and removing it unless every page holds it. A widget is dragged by its whole body to any cell and resized from any edge or corner as far as it may; the edges are invisible until the pointer is on one, which lights up its part of the border, and a widget never grows past the rows its content fills. While it moves, rounded cells show the grid, the room it will take is outlined and the widgets in its way make room, going back if it moves on. Widgets rise: every widget not pinned goes up until it touches the one above it, so no row is left empty above a widget; a pinned widget keeps its row. A widget may take fewer rows when wider (its bands). With the keyboard, the left and right arrows move the widget that has the focus by one cell, the up and down arrows move it past the next widget, and shift with the arrows resizes it; each move is read out. A widget of one size says so with a lock. Every change is saved as it is made. Add widget puts a new one, at its default size, in the first room that holds it, after asking for its settings; while its content loads it shows its shape. Restore the original widgets asks first, and goes back to the default arrangement without changing the content of the page. On a narrow screen the grid is one column in reading order, and widgets there are configured and removed but moved and resized on a wider one |
| One design | Every screen is built from the same patterns, and `tools/repo-check` keeps it so: a soft icon tile is `IconTile` (an icon, or a short text such as the number of a section, in a rounded square on the soft gradient of the brand); a section of a page is `SectionCard` (an icon, a title, what it is for, its actions and its content, with one spacing); a list of things is `RowList` of `Row` (an icon, what it is, a line about it and its actions, rounded and lit under the pointer, as the notifications are); what is known of one thing is `FactList` (each fact with its name beside it, above it on a phone); the title of a page comes from `PageHeader` (a way back, something before the title such as the picture of a person, a count beside it, what the page is for and its actions) or, before signing in, from `AuthHeading`. A heading or a tile written by hand is refused |
| Page header | An optional way back, the title, one line that says what the page is for, the actions of the page at its end and, under them, the tabs of what the page holds. Inside the frame of a course the title is smaller and there is no way back. On a wide window the pages of a course go past the column of the campus, by the room its index takes, so the index, the name and the tabs start at one edge |
| One item, one menu | What may be done with an item of a list that is edited in place is in one menu (`ItemMenu`), three dots that name the item, with what takes it away at the end. Its name is changed where it is read (`RenameInPlace`): a pencil opens the field, Enter or leaving it saves and Escape leaves the name as it was |
| Lists | A toolbar with a search that applies as the person types and a Filters button with the number of filters on, then the actions of the page. The table has a fixed height and a sticky head, with a compact pager under it: the sizes the list offers (12, 24, 48 and 96 unless a campus or a widget sets others, such as 5, 10 and 200), only those smaller than the list, then All up to 500 rows; with 10 items and 5, 10 and 200 offered, the choice is 5 or All, and when one choice is left none is shown. The name of a row opens it. An action a row cannot take is disabled, never hidden. A selection gets a bar over the list (`SelectionBar`) with how many rows are chosen and what may be done with them together; it reaches only the rows in sight, so what is asked for again lets go of the ones that left. What the person asks (search, filters, order, layout, page) stays in the address (`useAddress`), so a view can be shared and is there when they come back |
| Pages of one thing | `NavTabs`: the pages of a course, of an activity or of an area of the administration as tabs that stay on every one of them. They are links, the most used first. Those that do not fit go into *More*, at the end, after which come the ones always kept there because they are rarely used; the page open always shows. The pages inside one of them (the ways in and the groups of the participants) are the tabs of that page (`PageTabs`), kept in its address. The two levels never look alike: the pages of a place are words over a line, and the parts of a page are one small control of rounded segments under its title, which is how `Tabs` looks everywhere, in the administration and in dialogs too |
| Between pages | While the next page is read, the one in sight stays and a thin line moves under the bar; it shows only when it takes more than an instant |
| Order | What a person puts in order is moved with `OrderButtons`, an arrow up and one down that name what they move, whether or not it can be dragged too |
| Wider than its place | A table or anything else that may not fit scrolls inside a `ScrollRegion`, never the page; while something does not show, the keyboard reaches it and scrolls it |
| Forms in dialogs | `FormDialog`: its title, what it is for, its fields and at its foot Cancel and the button that sends it, which Enter does too. While it is sent it stays open and is not sent twice; what the API says of a field shows under that field |
| Cards of items | A grid of cards that open their item: a cover, its code and place ("CHE-132 · Chemistry"), its name, the start of its description and its facts (dates, language), with its state on the cover only when it is not the usual one. The same items can be shown as a list of rows (`ViewToggle`) |
| Covers | `CoverArt`: an item without an image of its own gets a cover composed from the colour roles of the theme, chosen from its id (the same item always looks the same, neighbours differ), with an icon of its subject |
| Welcome | The home opens with a band in the colours of the brand that greets the person and shows their figures at a glance (courses in progress, dates ahead and unread notifications), each a way into its page; whoever takes part in no course sees how much the catalogue holds |
| Progress | `ProgressRing` for the whole (a course), a thin bar for its parts (a section) |
| How many of a whole | `Tally`: a thin bar with its number beside it, one under another for the options of a question. One colour for all, since the length tells them apart and the text names them |
| Wizards | A stepper and the step in a card, with Previous and Next at its foot |
| Empty, loading and failure | Empty says why and what to do; loading shows the indicator; a failure says so, offers to try again, and leaves the frame working. Each area has its own (`error.tsx`, `loading.tsx`), a part of a page that is read on its own shows `Failure`, and a widget that fails leaves the others. A part the person may not see is left out; one that could not be read is never shown as empty |

## Texts and languages

No text a person reads is written in code: every one is a key with a text per language, so a language is added without touching code.

| Rule | How |
| --- | --- |
| Where texts live | One JSON file per language: the shell in `web/src/i18n/strings/<language>.json`; the UI module of a Kampus module or a plugin in `crates/<module>/web/strings/<language>.json`, every key starting with the name of its module (`courses.…`, `myplugin.…`) |
| Adding a language | Add `<language>.json` (such as `fr.json` or `pt-BR.json`) next to the English one in each strings folder. `npm run strings` (run by every build, check, test and dev server) gathers them into `src/i18n/generated`, a file per language, and the language is offered as soon as the shell has texts in it. The browser loads only the file of the language of the page, so a language more makes no page heavier |
| Missing texts | A text a language lacks shows in English, and a key with no text at all shows as itself, so a partial translation never breaks a page. English and Spanish are complete, which a test checks together with two things more: every text the code asks for exists, and no text is left that nobody asks for |
| Plugins | A plugin ships its strings folder with its UI module; the same command picks it up. A key outside the name of its module is refused when texts are gathered, so a plugin never overrides the texts of another |
| Placeholders | `{name}` in a text is filled by the caller: `t("pager.range", { from, to, total })` |
| Components | Components of `@kampus/ui` hold no text of their own: every label, title and message comes from the caller |
| Formats | Dates, days and numbers go through the formatters of the language (`date`, `day`, `relative`, `number`), never by hand, and moments are told in the time zone of the profile of the reader, or in the one of their device. A field of a day and time is filled and read with `momentInput` and `momentOf`, in that same zone; a day chosen as such, such as the first one of a course, is the same day everywhere (`calendarDay`, `dayInput`) |
| Words of the domain | What a campus calls a course or a category comes from the terms of customisation (RN-212), named in the texts: [the words of a campus](#the-words-of-a-campus) |

### The words of a campus

A text never writes a word a campus may rename (course, category, section, activity, material, or a term of a plugin): it names the term, and the client puts there the word of the campus, or of the course in its pages.

| In the text | English | Spanish | With *asignatura* |
| --- | --- | --- | --- |
| `{courses.course}` | course | curso | asignatura |
| `{Courses.course:many}` | Courses | Cursos | Asignaturas |
| `{courses.course:a}` | a course, *an assignment* | | |
| `Volver {courses.course:al}` | | Volver al curso | Volver a la asignatura |
| `{Courses.course} cread{courses.course:o}.` | | Curso creado. | Asignatura creada. |

- A capital at the start of the name gives a capital at the start of what is written; `:many` gives the word for several.
- Any other form is a text of the language, `grammar.<form>`, with `{word}` where the word goes (`grammar.al`: "al {word}"), or without it for what agrees with the word (`grammar.o`: "o"). It may have variants for several (`.many`), for a gender (`.feminine`, `.neuter`) and for the words whose sound changes the article (`.sound`), which `grammar.sound` tells with a regular expression: `grammar.a.sound` is "an {word}". Each language has the forms its sentences need, so a new one brings its own.
- The word a text gets when nobody renamed it is in the texts of the module that declares it: `<code>.term.one`, `<code>.term.many` and, in a language with genders, `<code>.term.gender`. A test of the server compares them with the declaration, and one of the client looks for terms and forms that do not exist.
- What the server writes itself, `<type>.mail` and `<type>.notification`, names no term: it says the plain word.
- A component that needs a word on its own asks for it: `useTerms(scope)` or `requestTerms(scope)`.

## Theming per scope

The platform, a tenant, a campus, a category or a course sets the tokens of its theme; a scope below inherits them unless it sets its own or a scope above locks them.

| Step | What happens |
| --- | --- |
| Default | The tokens of `@kampus/ui` hold Didactika's theme in both schemes |
| A scope sets tokens | Seed colours, typefaces, size, radius, density, motion and preferred scheme; the server grows the roles of both schemes, keeping WCAG 2.2 AA contrast |
| A page renders | The server of the client reads the theme of the scope of the page and makes the MUI theme from it before the first paint; a missing role falls back to Didactika's |
| The person chooses | Light, dark or like the device, kept in their browser and applied before the page shows |

The default theme and the one the server grows for the default tokens are the same; a test of the customisation module compares them.

### Later phases

| What | How it will work |
| --- | --- |
| Every colour | Beyond the seeds, an advanced mode sets any colour role of either scheme, checked for contrast like the grown ones |
| Logos and favicon | The logo for light and dark backgrounds, the compact mark, the favicon and the application icon. They are uploaded once, and the sizes a browser asks for are derived from them |
| Brand images | The image of the sign-in page, the default cover of a course, the header of mail |
| Icon set | The style of Material Symbols (rounded, outlined or sharp), filled or not, and their weight |
| Own icons | Any icon replaced by an uploaded SVG or PNG, sanitised when stored. The editor lists every icon name with search, a preview and a way back. Rules can scope an override to a page kind or a region. Packages carry overrides to other scopes and campuses |

## Adding to the design system

1. Look for an existing component or pattern first. A screen that needs something new asks for it here, not in its module.
2. A component is a folder in `web/ui/src/components/<Component>/` with `<Component>.tsx` and `index.ts`. It wraps MUI, takes its look from the theme, and states its meaning in its documentation comment.
3. Every text is a key of a strings file (see Texts and languages) and comes from the caller; every colour is a role; corners, sizes and motion come from the theme.
4. Tests in `web/ui/tests/` run in Chromium: behaviour, keyboard, and axe in both schemes.
5. It is in a picture of `web/ui/tests/visual/pictures.test.tsx`, which fails while a component or a pattern is in none (see Pictures).
6. This document and the changelog say what it is for.

## Pictures

Every component and pattern has a picture in light and in dark, kept in `web/ui/tests/visual/pictures/` and compared by `npm run visual -w @kampus/ui`. Each picture shows a few things that go together, with invented data, still animations, the fonts read and the pointer away, so a difference points at one place.

| Question | Answer |
| --- | --- |
| Where they are made and compared | Only in the image `mcr.microsoft.com/playwright:v1.65.1-noble`, as the `web` job of the CI does: another system draws letters and corners its own way. Its version is that of `playwright` in `package.json`, and both change together |
| How much may differ | 20 pixels of a picture, and 2% of the colour of each. The image draws the same every time, so this only leaves room for the rounding of another processor. A wider margin (10% of the colour) was tried and let a badge change from the blue of information to the colour of the brand |
| What to do when one differs | Look at the picture, the reference and the difference in `web/ui/.vitest` (the CI keeps them with the run that failed). When the change is not wanted, mend the code; when it is, renew the pictures |
| How they are renewed | With the command below, in the same change as the code; the reviewer sees each picture before and after |
| What they weigh | About 600 kB, and less than 2 MB always: a picture shows a component and its states, never a page |

```sh
docker run --rm --ipc=host -v "$PWD:/work" -v /work/node_modules -w /work \
  mcr.microsoft.com/playwright:v1.65.1-noble \
  sh -c "npm ci && npm run visual -w @kampus/ui -- --update"
```
