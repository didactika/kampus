---
id: DESIGN-SDK-THREATS
status: accepted
origin: requirements
sourceOfTruth: model
---

# Threat model of installable plugins

What a plugin installed on a campus could try, what stops it, and what is left. An installed plugin is **code of somebody else**: it is treated as hostile even when its publisher is trusted, since a publisher can be careless or be broken into (RNF-012, DEC-068, DEC-096).

## What is protected

| Asset | From |
| --- | --- |
| The data of the campus, above all of its people | reading or changing what the plugin was not granted, or the person it works for may not see |
| The server and the network it runs in | running code outside the sandbox, or reaching inner services through the server |
| The service | one plugin that takes the processors, the memory, the connections of the database or the disk |
| The browser of each person | scripts, or links that take somewhere they do not expect |
| The decision of the administrator | a package that is not what it says, or that asks for more than it shows |

## Who is trusted

| Party | Trust |
| --- | --- |
| Administrator who installs | trusted to decide; shown what is asked for, why, and how risky it is |
| Publisher whose key the campus knows | trusted to be who they say they are, not to be right |
| The component, its manifest, texts, icons and everything it answers | not trusted: checked at every step |
| Wasmtime and the compiler of the host | trusted, kept on the last version (advisories are watched by `cargo deny`) |

## Threats and what answers them

| # | A plugin that… | What answers it | Tested |
| --- | --- | --- | --- |
| 1 | runs machine code, or reads the memory of the server | WebAssembly: it is compiled here from the component, never taken compiled; no `unsafe` in the host but what the macro of Wasmtime writes | — |
| 2 | asks for the system: files, clocks, environment, sockets | no WASI; a component that imports anything outside `kampus:plugin` is not loaded | `isolation` |
| 3 | uses what it was not granted | refused when it is loaded, by its imports, and again in every call | `isolation` |
| 4 | never ends | fuel ends the computation; every 10 ms the instance gives way, and past its time it is dropped, whatever it is doing | `isolation` |
| 5 | takes all the memory | 64 MiB for all its memories together, from a pool of a fixed size; its stack has its own bound | `isolation` |
| 6 | asks the campus without end to load the database | a number of calls per call, statements with a time of their own, rows and bytes of an answer bounded while they are read | `isolation`, `storage` |
| 7 | takes every turn, so that others wait | turns for each plugin inside the turns of all; who waits too long is told to try later | `isolation` |
| 8 | leaves something in memory for the next person, or reads what another left | an instance per call; memory and stacks are cleared before they are used again | `isolation` |
| 9 | reads or writes tables of others | it names a table and gets it from its own manifest, never a statement; names are of letters, digits and `_`, values are always parameters; its schema is its own | `isolation`, `storage` |
| 10 | changes half of something, or tells of what did not happen | one list of changes, one transaction, with its events and jobs | `running`, `storage` |
| 11 | reads people or courses the person may not see | the interfaces answer as the campus answers that person; nobody holds a permission in a job or an event | module `plugins` |
| 12 | listens to everything to learn what it was not granted | `listen` is a capability; each event is named and shown to the administrator, and "every event" cannot be named | `manifest` |
| 13 | reaches the inner network, or the metadata of the cloud, through the server | only `https`, only port 443, only names declared whole; every address the name leads to has to be public, and the one checked is the one used; no redirects followed, no proxy; names of inner networks cannot be declared | `isolation`, `outbound` |
| 14 | hides a second request in its headers, or says it is another host | the headers of the connection are refused, and so are line ends | `outbound` |
| 15 | sends out the personal data it reads | `http` and `read:people` are of high risk and shown together; each host is named; the log says each request | administration |
| 16 | answers something huge, deep or false | bytes counted when they are handed over, size checked, documents read with a bound on their depth | `isolation` |
| 17 | puts scripts, styles or addresses of others in the page | a view is a document of known elements, checked whole before anybody sees it; texts are texts; an image is a file of the plugin; links go to the campus, or say they leave it and where to | `kampus-view`, `plugin_views`, client |
| 18 | sends a person to another site after an action | only a path of the campus is accepted | `running` |
| 19 | arrives changed, or as somebody else | digest and ed25519 signature over the whole package, publishers known by their key; unsigned ones only where the operator allows it | module `plugins` |
| 20 | is a package made to break who opens it: paths outside, files that grow, thousands of files | the archive is read in memory, by name, only known names, with a bound on number and size after expansion | module `plugins` |
| 21 | asks for more in an upgrade | the version that runs goes on until the new capabilities are granted (RN-205) | module `plugins` |
| 22 | takes the name of another plugin, or the permissions of a module | its name starts everything it declares; an id belongs to its publisher, and a name to one plugin | module `plugins` |
| 23 | cannot be removed | removing runs none of its code | module `plugins` |
| 24 | fails again and again | each failure is recorded; after several in a row it is disabled and the administrators are told (RN-208) | module `plugins` |
| 25 | is swapped between what the administrator read and what they grant | the grant repeats the digest of the package and the exact list of what it asks for; another package or another list is refused | module `plugins` |
| 26 | was signed by a publisher that is trusted no more | the trust is checked again when it is granted, not only when it is uploaded | module `plugins` |
| 27 | takes the place of a plugin that was removed, to find its settings and permissions | the id and the name of a removed plugin stay its own, and so does its publisher | module `plugins` |
| 28 | is changed in the database after it was installed | the digest of the component is checked each time it is loaded; whoever writes in the database already has the campus | module `plugins` |
| 29 | does something as the administrator who installs it | it prepares what it needs working for nobody | module `plugins` |
| 30 | keeps the campus from starting with what it declares | the campus starts without what plugins declare when it does not go in, and says so in the log | — |

| 31 | changes something because somebody only opened a page, from a link of another site or seeing the campus as another role | while it shows something every change is refused, and only a `GET` leaves the server; an action is a request of the client of the campus, and none is taken while seeing as another role | `isolation`, `plugin_views` |
| 32 | is called with settings, a place or a page somebody made up | the campus reads the page as the person sees it and takes the settings from there; the browser only says which place | `plugin_views` |
| 33 | shows a file of another plugin, of another course or of a person | links are given only to the images the plugin keeps in the scope of the call, by the same rule as reading them | `plugin_views` |
| 34 | gets the browser to fill in what it keeps, or passes for the campus | no field for a password, and no field has a name in the page; its name is under everything it shows; its texts never take the place of those of the campus | client |
| 35 | makes every page slow | its limits of time; a page waits less than a second for the widgets of plugins, which then arrive later | client |
| 36 | is reached with an API token that was given for something else | what a plugin shows is for the person who looks at it, and no API token reaches it | `tokens` |
| 37 | is installed by somebody who took the session of an administrator, or found it open | granting a version, trusting a publisher and removing a plugin need a recent sign-in, so a session alone is not enough | module `plugins` |

## What is left

- **A flaw of Wasmtime** would put the plugin inside the process of the server. It is kept up to date; an operator that wants another wall runs the server with the usual limits of its container. The features not used (threads, garbage collection, the asynchronous component model, precompiled code) are not built in.
- **Data given on purpose.** A plugin with `read:people` and a host of the internet may send there what it reads: that is what it was granted. The administrator reads the reasons and the host before.
- **Room in the database.** A plugin may fill its own tables, at the speed its limits allow. Administration shows how much each one takes.
- **Time of other calls.** Side channels between plugins in the same process (speculation, time) are what the processor and Wasmtime leave; there is no secret of the server in the memory a plugin may address.
- **Disabled on purpose.** A person who finds how to make a plugin fail may have it disabled for everybody. It is told, nothing is lost, and enabling it is one click; a page that fails for a day is worse.
- **The machine of whoever publishes.** The key a publisher signs with is a file on it, readable by its owner alone, and building a plugin runs the code of what it depends on, as with any crate. Who takes the key signs as the publisher until each campus stops trusting it; a campus may trust a second key beside the first, so a key is changed without a gap.
- **Texts that deceive.** A plugin may write "enter your password" in its view. Views have no field for passwords, and the page says which plugin draws it.
