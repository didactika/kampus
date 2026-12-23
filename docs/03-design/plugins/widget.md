---
id: DESIGN-PLUGINS-WIDGET
status: accepted
---

# Widget plugins

A widget shows something on a page arranged as a grid: the home of each person, the page of a course (DEC-090). Every widget, of the core or not, is a plugin of this type (DEC-091), in `crates/widget/plugins/<name>`, built on `kampus-widget`. The [plugins guide](./README.md) has the rules every plugin keeps; this page adds what a widget declares and how it renders.

## Structure

```text
crates/widget/plugins/<name>/
├── Cargo.toml                       kampus-widget-<name>, kind module; depends on kampus-common, kampus-db,
│                                    kampus-module and kampus-widget
├── version.toml                     [requires]: customise, and the core modules whose data it shows
├── src/
│   ├── lib.rs                       pub mod db, module, permissions, settings
│   ├── module.rs                    MODULE, named widget_<name>, with widgets: settings::customise::WIDGETS
│   ├── db/steps.rs                  usually no steps: what it shows belongs to core modules
│   ├── permissions/                 usually none: it shows only what the reader may already see
│   └── settings/customise.rs        WIDGETS: its one declaration
├── tests/unit/conformance.rs        kampus_widget::conformance::problems(&MODULE) is empty
└── web/
    ├── package.json                 @kampus/widget-<name>, exports ./src/index.ts
    ├── src/index.ts                 export const widget: WidgetPlugin = { code: "widget_<name>", render }
    ├── src/<Name>Widget.tsx         the server component that renders it
    └── strings/en.json, es.json     widget_<name>.name and .about, .setting.<key> for each setting,
                                     .choice.<key>.<option> for each option, and its own texts
```

## The declaration

| Field | Meaning |
| --- | --- |
| `code` | The name of the plugin, `widget_<name>` |
| `summary` | What it shows, in English, for the administration |
| `icon` | Its icon, by the name the design system gives it |
| `single` | A page holds it once at most (the welcome, the content of a course) |
| `required` | Every page it goes on holds it, at one size and never removed, though it may move (the content and the summary of a course); a required widget is single and of one size |
| `sizes` | For each page kind it goes on, its smallest, default and largest size in cells and how it may be resized; it goes on no other page kind. `WidgetSize::fixed` gives one size |
| `grows` (of a size) | Its height is the height of its content, however tall, and only its width is chosen: resized horizontally or not at all. The text widget grows, so a long text is never cut |
| `bands` (of a size) | The heights it takes between two widths, when it needs fewer rows wider: the welcome takes up to six rows at six columns and up to four when wider. Every width is in one band at most, and the default size keeps to its band |
| `settings` | Its settings, each with its kind and default, whether it may not be left empty (`required`) and whether a text takes one value per language (`translatable`). The kind `rich_text` holds HTML in the format of user content, sanitised by the server when it is written and when it is read. A default is a value of its kind; only texts are `required` or `translatable`; a widget does not choose plugins (`ValueKind::Plugin`), which the editor of a page cannot offer |

The server checks the sizes against the grid of each page kind when it reads the declarations and warns in its log of those it leaves out, such as one for a page kind no module of the build declares. It refuses a layout with a rectangle outside them, two of a single widget or a required one left out, and places a required widget that a layout written before lacks in the first room that holds it. When a new version of a widget drops a setting or changes its kind, the placements that hold a value it no longer takes read its default, so a widget only ever receives values it declares.

## Rendering

- The render function is a server component. It receives its settings with their defaults, the page it is on (the campus and, on a course, what the page read of it), its **size in cells** and the **language** of the reader, in which a text written per language is read (`translated` of the host API).
- It must look right at **every size it allows**, from its smallest to its largest: it chooses how much to show from its size (`fitting` and `heightOf` of the host API help, with the height of the rows of the page, `size.row`; cells alone are not pixels, since a page kind chooses compact, regular or tall rows), keeps its heading and footer fixed and scrolls only its list, and never spills out of its rectangle.
- One that fails does not take the page with it: its place says that the content could not be loaded, and the others stay. It still answers the absence of data itself (`optional` of the host API gives a fallback for what the reader may not see), since a failure is all the reader is told.
- It reads data only through the host API and the API of the core, as the reader; it never calls another plugin.
- Its texts come from its strings; it writes none in code.
- A text the person writes on the widget is rendered with `EditableText` or `EditableRichText` of the host API: outside the editor they show the text in the language of the reader, and while the page is arranged they are its fields. Rich text read elsewhere is shown with `RichText`, and a plugin adds formats to the rich editor with `registerEditorExtension`.

## Checklist

1. The declaration passes the conformance rules, and `tests/unit/conformance.rs` runs them.
2. The widget is correct at its smallest and its largest size on every page kind it declares, in light and dark, and on a narrow screen.
3. `single` and `required` say what the widget is, not what a page happens to hold.
4. Its strings exist in every language of the repository, the names of its settings and of their options among them.
5. `tools/repo-check` is green: folder, package, imports.
