---
id: DESIGN-MOODLE2KAMPUS-LOGIC
status: accepted
origin: requirements
sourceOfTruth: model
---

# The logic of a plugin

`src/logic` writes the functions of a plugin in Rust, statement by statement, from its syntax tree. It writes only what has a certain equal in Kampus: a function that builds and does something else is worse than one that says it is not written (DEC-130).

## The pieces

Each function is a piece of the service, in `src/service/<file>.rs`: those that an operation, a job or a listener calls, and the functions and methods of the code of the plugin. A piece has one of three states:

| State | What the function does |
| --- | --- |
| `written` | All the plugin did, as far as the converter knows. A person reads it too before the plugin is used |
| `partly` | What came before the first step that is not certain, while it changes nothing: usually, what it reads and the permissions it asks for. Then it answers `<component>.not_written` |
| `waiting` | It answers `<component>.not_written`, a `503` in an operation; it never panics |

The documentation of a function that is written says that it is a draft and where the one it comes from is, to read one against the other. That of a function that is not whole tells in words what is left, why it stops and the line of the plugin where it does. The source of the plugin is never written in the converted one.

## How a function is read

1. What it takes comes from its types, its documentation, its defaults and the names of its parameters, in that order. A record of which only the identifier is read is taken as its identifier; one named as a table of the plugin is a row of it; `course` is a course. What nothing says is a JSON value, which stops the function where it is used. A parameter the function asks about (`if (!$id)`, `empty`, a default of `null` or `false`) may be without a value.
2. Its body runs over values with a type: a text, a whole number, an exact number, an instant, an identifier, a scope, a row, a course, a list of them, one that may not be there. A record that is being filled is known field by field, so a new row, an event or an answer is written with all it has at once.
3. A value that may not be there has to be looked at before it is used, as Rust asks; the plugin does it with `if (!$row)`, `??` and the like. Where it does not, the function stops.
4. What it answers is known at the end of the first reading, and a second one writes it.
5. Names that nobody uses go away. Two changes or more, those of a loop, and a change with the event that tells it go in one transaction, unless something between them asks for a connection of its own.

A function calls another one of the plugin by its signature. One that is not whole can be called while nothing was changed yet: the error it answers undoes nothing.

## What each name holds

The converter follows what each variable holds at each step (`known.rs`). What it does not follow for certain is not known from there on, and a function that reads it stops.

| Where | What is known after it |
| --- | --- |
| A branch | What every way that goes on agrees on. A variable each of them gives a value of the same type to is declared before the branch. One that only some of them give a value to, and had none before, is not known |
| A loop | What it changes is what it was before the first turn or what any turn left, so what was known of it is forgotten before the first turn is read. What is given inside for the first time is not known after it, and neither are the names of its element and its key |
| `break`, `continue`, an early answer | They are ways of their own: what was known there counts where they arrive |
| `try` | The function stops, because what ran before the failure is not known |
| A reference, a global, `static`, a parameter changed for whoever calls | The function stops |
| An object with two names (`objects.rs`) | In the plugin both are the same one, and in Rust each is its own. It may be read by both, and a change of either stops the function |
| A value given in the middle of an expression | What was read before it in the same expression has to be the same after it, or the function stops |
| `switch` | A case that goes on with the next one stops the function |

A name that hides another one of an outer block is given another name.

## Nothing, no, zero and empty

They are different things in a plugin, and its loose comparisons mix them. For each value the converter knows how it may be without one, from where it comes: a column that may be empty, one whose 0 is no instant, a row that was not found, a default.

| The value | What `if ($x)`, `empty($x)` or `$x == 0` becomes |
| --- | --- |
| A row, an identifier, an instant | Whether it is there |
| A whole number | Whether it is 0, or is not there |
| A text | Whether it is empty or `"0"`, or is not there |
| A list | Whether it has nothing in it |

A question whose answer would always be the same stops the function: whoever wrote it knew of another answer, so what the converter knows of the value is not all. A type that is declared changes in the plugin what is of another one, so a function that declares a text and answers no stops too, and one that declares a list and answers a row. A function that answers no in one place and nothing in another stops, because in Kampus both are the same nothing.

A parameter that names a row or an instant may be nothing when its value goes to a column that had 0 for none, is compared with one, or goes to another function that takes nothing there. When its type does not say that nothing is 0, the function stops.

A comparison that tells them apart (`=== null`, `=== false`, `=== 0`, `isset`, `??`) is written when the value can be without one in that way only. Otherwise the function stops: a column that was 0 and now is empty cannot answer what was asked. Two texts that may be numbers are only compared with their types, because `"10" == "1e1"` there.

A column of one digit says yes or no only when the code of the plugin uses it so; if not, it is a number ([tables](./declarations.md#tables)).

## Names and constants

A text that names something of the plugin has the name of now: a permission, an event, the plugin itself. The name of a table, of a permission of the platform or of a class stops the function. So do the address of a page, a name put together with that of the plugin, as the one of a picture, and any text of a function that by its own name answers tables, columns or fields. A constant outside a class is known when the plugin gives it a value once, or always the same, in a file that is not a page and without a condition; those of a page only hold while that page is asked for.

## What is written

| In the plugin | In Kampus |
| --- | --- |
| Reads of one table by its columns, by a list or by a simple condition; one row, many, a column, how many, whether there is one | The same query, with every value bound, and a type for each row in `src/db/rows.rs` |
| New rows, changes and deletions of one table | The same, with the identifier of the new row made before |
| Permissions of the plugin in the campus, a course or an activity | `require` and `may`, with the person who asks or another one. Entering a course or an activity asks for the same as its page (`enter`) |
| Settings of the plugin | `setting_on`, `setting_number` and `setting_text`, in the scope of the campus |
| Events of the plugin | `publish_in`, with the transaction of the change |
| Notifications without a text of their own | `tell` |
| Caches of the plugin | `forget` |
| Whether somebody takes part in a course, with an enrolment that is in force; the course by its identifier | `takes_part`, `courses` |
| Texts of the plugin without values | The key of the text, which the client shows in the language of whoever reads |
| A text made ready for a page (`s`, `format_string`), given as it is | The text, because the client makes it ready |
| What is told to whoever looks at the console (`mtrace`, `debugging`) | Nothing, and the documentation of the function says so |
| The present, spans of days, hours and minutes, comparisons of instants | `Timestamp`, `later`, `between` |
| What an event carries | `carried`, by the field of its payload (`carries` in `equivalences.toml`) |
| Conditions, loops over a list, `break`, `continue`, early answers, errors of the plugin | The same |
| Texts put together, whole numbers, exact numbers, lists | The same |

## What stops a function

A statement of SQL written by hand, whole or a part of it kept in a text, a method that a class extending this one has or may have too, because which one runs depends on the object: a class made to be extended may have others in other plugins, unless the method is final or private, a table of the platform, something of the platform without an equal, the page and the session, an object with a state of its own, a record without a type, a function given to another one, an `isset` over what is not known, a division, a text ready for a page that is used for something else, a query whose order or whose extra arguments the converter does not read, whatever [is not followed for certain](#what-each-name-holds), and a comparison of values of different types. The report says which one for each function, and how many stop for each reason.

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
| `body.rs` | The statements |
| `names.rs` | The names that are others now, and the constants outside classes |
| `known.rs`, `objects.rs` | What each variable holds at each step, and where several ways meet; the objects that two names may have |
| `expr.rs`, `condition.rs`, `value.rs` | Values, conditions and their types |
| `calls.rs`, `data.rs`, `filter.rs` | The calls of the platform, of the plugin and of the language; the queries; the conditions of a query |
| `taken.rs`, `told.rs` | What a function takes; what is left of it, in words |
| `out.rs` | The statements in Rust before they are text: what nobody uses goes away and what goes together gets its transaction |

## How it is known to be right

- **A set of traps.** `tests/fixtures/local_traps` is an invented plugin whose functions have one thing each that is easy to get wrong: a loop that adds up, an early exit, a name that hides another, a reference, a default, a loose comparison, a division, a text that is a number, a query without an order, the last row that wins, a row that is missing. Each one either stops, and the test says why, or is run by `tests/converted` with values worked out by hand.
- **Samples.** Whole functions of real plugins are read against their originals, by a person, some of each kind: short, with a loop, with a branch, with a change of the tables. Whether a function builds, or a plugin installs, does not say that it does what it did. A fault is corrected for all that are like it and added to the traps, and another sample is taken.
- **All of them, once.** The whole functions of 411 real plugins were read one by one against their originals, or compared by a program when their texts say the same: of 7,390 functions, 441 are whole (6.0 %), 344 are begun (4.7 %) and 6,605 are left with their package ([the last count](./suite.md#the-last-count)). The first count was 610: what was missing from it was wrong or could not be told for certain, and stops now. The faults that were found are corrected and none is known; that is not a proof that there is none.
