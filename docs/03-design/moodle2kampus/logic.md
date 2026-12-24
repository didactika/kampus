---
id: DESIGN-MOODLE2KAMPUS-LOGIC
status: accepted
origin: requirements
sourceOfTruth: model
---

# The logic of a plugin

`src/logic` writes the functions of a plugin in Rust, statement by statement, from its syntax tree. It writes only what has a certain equal in Kampus: a function that builds and does something else is worse than one that says it is not written.

## The pieces

Each function is a piece of the service, in `src/service/<file>.rs`: those that an operation, a job or a listener calls, and the functions and methods of the code of the plugin. A piece has one of three states:

| State | What the function does |
| --- | --- |
| `written` | All the plugin did |
| `partly` | What came before the first step that is not certain, while it changes nothing: usually, what it reads and the permissions it asks for. Then it answers `<component>.not_written` |
| `waiting` | It answers `<component>.not_written`, a `503` in an operation; it never panics |

The documentation of a function that is not whole tells in words what is left, why it stops and the line of the plugin where it does. The source of the plugin is never written in the converted one.

## How a function is read

1. What it takes comes from its types, its documentation, its defaults and the names of its parameters, in that order. A record of which only the identifier is read is taken as its identifier; one named as a table of the plugin is a row of it; `course` is a course. What nothing says is a JSON value, which stops the function where it is used.
2. Its body runs over values with a type: a text, a whole number, an exact number, an instant, an identifier, a scope, a row, a course, a list of them, one that may not be there. A record that is being filled is known field by field, so a new row, an event or an answer is written with all it has at once.
3. A value that may not be there has to be looked at before it is used, as Rust asks; the plugin does it with `if (!$row)`, `??` and the like. Where it does not, the function stops.
4. What it answers is known at the end of the first reading, and a second one writes it.
5. Names that nobody uses go away. Two changes or more, those of a loop, and a change with the event that tells it go in one transaction, unless something between them asks for a connection of its own.

A function calls another one of the plugin by its signature. One that is not whole can be called while nothing was changed yet: the error it answers undoes nothing.

## What is written

| In the plugin | In Kampus |
| --- | --- |
| Reads of one table by its columns, by a list or by a simple condition; one row, many, a column, how many, whether there is one | The same query, with every value bound, and a type for each row in `src/db/rows.rs` |
| New rows, changes and deletions of one table | The same, with the identifier of the new row made before |
| Permissions of the plugin in the campus, a course or an activity | `require` and `may`, with the person who asks or another one |
| Settings of the plugin | `setting_on`, `setting_number` and `setting_text`, in the scope of the campus |
| Events of the plugin | `publish_in`, with the transaction of the change |
| Notifications without a text of their own | `tell` |
| Caches of the plugin | `forget` |
| Whether somebody takes part in a course, the course by its identifier | `takes_part`, `courses` |
| The present, spans of days, hours and minutes, comparisons of instants | `Timestamp`, `later`, `between` |
| What an event carries | `carried`, by the field of its payload (`carries` in `equivalences.toml`) |
| Conditions, loops over a list, `break`, `continue`, early answers, errors of the plugin | The same |
| Texts put together, whole numbers, exact numbers, lists | The same |

## What stops a function

A statement of SQL written by hand, whole or a part of it kept in a text, a method that a class extending this one has too, because which one runs depends on the object, a table of the platform, something of the platform without an equal, the page and the session, an object with a state of its own, a record without a type, a function given to another one, an `isset` over what is not known, a division, and a comparison of values of different types. The report says which one for each function, and how many stop for each reason.

## Values that change on the way

| In the plugin | In Kampus | Consequence |
| --- | --- | --- |
| An identifier is a number | A `Uuid` | `empty($id)` is whether it is there |
| An instant is a number of seconds, and 0 is none | A `Timestamp`, or none when its column may be without it | A comparison with 0 is whether it is there |
| A number with decimals is a floating one | `Decimal` | It is exact |
| A whole number that grows too much becomes one with decimals | It stays at the end of its range (`saturating_add`, `saturating_sub`, `saturating_mul`), and an instant at the last one a date holds | What a person sends never overflows nor stops the process |
| A row that is not there is `false` | `None` | |
| A row that has to be there throws | `not_found`, `<component>.<table>_missing` | |

## Structure

| File | What it has |
| --- | --- |
| `mod.rs` | The plugin while it is translated: its classes, constants, tables and functions, and what each one is once it is done |
| `body.rs` | The statements, the variables and what is known of each one at each moment |
| `expr.rs`, `condition.rs`, `value.rs` | Values, conditions and their types |
| `calls.rs`, `data.rs`, `filter.rs` | The calls of the platform, of the plugin and of the language; the queries; the conditions of a query |
| `taken.rs`, `told.rs` | What a function takes; what is left of it, in words |
| `out.rs` | The statements in Rust before they are text: what nobody uses goes away and what goes together gets its transaction |
