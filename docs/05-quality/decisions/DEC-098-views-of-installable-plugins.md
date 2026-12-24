---
id: DEC-098
status: accepted
---

# DEC-098 An installable plugin says what to show, and the campus draws it

- Date: 2026-12-24
- Context: DEC-096 and DEC-097 run a plugin on the server. What it shows reaches the browser of every person, where the campus keeps their session. A native plugin brings React components, built and reviewed with the campus; one that is installed cannot.
- Options considered:
  - HTML that the campus sanitises; each plugin has a look of its own, nothing in it can be pressed, and every hole of the sanitiser is a hole of the campus.
  - A frame of another origin with the page of the plugin; it needs an origin for each plugin, does not take the theme, the language or the height of its place, and is hard to use with a screen reader.
  - WebAssembly in the browser; it needs scripts of the plugin there, which is what has to be kept out.
  - A document with the elements the campus knows, which it draws with its own components (chosen).
- Decision:
  - **A view is a typed tree with a version.** Its elements say what something is (a heading, a text, a number, an instant, a list, a table with pages, a form, a button) and never how it looks. The campus chooses the component, the colour, the order of the headings and what a narrow screen does. The types are a crate of their own, `kampus-view`, which the host reads with and plugins write with.
  - **What it does not know is an error.** The host reads the whole document and checks it before anybody sees it: known elements and fields, 5 000 elements and 6 levels at most, texts with an end, links to a path of the campus or to a site by `https`. A view that is not right is a failure of the plugin, recorded as any other.
  - **Texts are texts**, in the language of the person, which the plugin is told. There is no field for a password, and the names of fields never reach the page, so no browser fills one in with what it keeps.
  - **An image is a file of the plugin**, by its identifier: the campus gives a link to those the plugin keeps in that scope, good for a few minutes. An address of another site is never loaded, so nobody outside learns who looks.
  - **What is pressed goes back to the plugin**: an action with what it receives. It answers another view, a message, or a page of the campus to go to. What comes from the browser is not trusted: the campus says again who calls, where, and with which settings, and the plugin checks the rest.
  - **Showing changes nothing.** While it renders, a plugin may read and not write, publish, leave work or send anything to other systems but a `GET`. A page is opened by a link of another site, and by who sees the campus as another role; an action needs a request of the client of the campus.
  - **The settings of a widget are those of the page.** The browser says at which place of which page the widget is, and the campus reads the page as that person sees it: a widget that is not there, or on a page they may not open, is not found.
  - **It says who it is.** Under what a plugin shows is the name of the plugin, and a link that leaves the campus says where it goes.
  - **It weighs nothing where there is none.** What draws views is loaded only by the pages where a plugin shows something, and a page waits less than a second for the widgets of plugins: a slow one arrives later.
- Consequences:
  - A plugin cannot do in the browser what the elements do not offer, such as dragging things. When several ask for the same, it becomes an element, in a version that only adds; whoever needs more writes a native plugin.
  - A widget costs a call to the server each time its page is read.
  - A visitor who opens a public page sees the widgets of plugins that are on it; the pages of local plugins ask for signing in.
- Affected artifacts: `crates/view`, `crates/plugin-host`, `crates/plugins`, `web/src/features/plugins`, the [plugin SDK](../../03-design/sdk/README.md), the [plugins API](../../03-design/api/plugins.openapi.yaml), the [threat model](../../03-design/sdk/threat-model.md).
- Refines: DEC-069, DEC-096.
