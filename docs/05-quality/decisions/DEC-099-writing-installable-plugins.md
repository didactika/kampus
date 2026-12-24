---
id: DEC-099
status: accepted
---

# DEC-099 An installable plugin is a small crate, tested in the engine of the campus

- Date: 2026-12-24
- Context: a component that follows `kampus.wit` can be made with any language that compiles to WebAssembly, but doing it by hand needs the interfaces turned into code, a world exported whole, an encoder, a manifest, a package and a signature. Whoever writes a widget wants to write a widget.
- Options considered:
  - Only the interfaces, and the public tools of the component model for the rest; each plugin repeats the same glue, and nothing tells before it is installed that a campus will refuse it.
  - A macro that writes a plugin from annotations; little to write, but what fails is told in code nobody wrote, and it hides what the plugin is asked.
  - A crate with the interfaces as functions and one trait for each type, and a tool that starts, tests and packs (chosen).
  - A harness that imitates the campus with a library linked natively; it is quick, but what runs is not what is installed: neither the limits, nor the capabilities, nor the component are proved.
- Decision:
  - **`kampus-sdk` is what a plugin is compiled with.** It has a trait with what every plugin answers, all of it answered already, and one for each type: `Widget` and `Pages`. A plugin writes what it shows and what its actions do, and one line that says which type it is. What the campus gives is functions; a row is a structure; a problem is an error with its code and its fields. It takes nothing that needs a system, so it compiles to `wasm32-unknown-unknown`, and the engine keeps offering no WASI.
  - **The interfaces have one source.** The crate generates them from `crates/plugin-host/wit/kampus.wit`, the file the host reads, and the views are the crate `kampus-view` the campus checks them with.
  - **`kampus-sdk-tools` runs the package itself.** The tests of a plugin build it, pack it, read it back as a campus does and run it in the same engine, with its limits and only the capabilities its manifest asks for; the campus around it is in memory. A test says who looks and what they do, and reads what they see.
  - **The tool is `kampus`, apart from the server.** `kampus plugin new`, `test`, `pack`, `key` and `show` are for whoever writes plugins, on their machine; `kampus-server` is for whoever operates a campus, and its image carries no compiler.
  - **The tool has an image of its own**, `tools/kampus/Dockerfile`, for whoever has Docker and not Rust. It is built with one command from the address of the repository, without a copy of it. In it, cargo takes the SDK from the image and works without a network, with what a new plugin needs already compiled; what `new` writes is the same as outside, with the same versions, so a plugin goes from one to the other. When releases are published, the image is one more thing they carry.
  - **The templates are the samples.** What `new` writes is the sample of that type, in `samples/plugins`, with other names. The samples are built, tested, installed and used by the tests of the repository, so what a developer starts from always works with this version.
  - **It is taken from the repository, at the branch of a release**, as the crates of Kampus are not published in a registry (DEC-081); the `Cargo.lock` of the plugin keeps the exact state it was built with, and starts as that of Kampus, so a new plugin is built with the versions the release was tested with. The range of the contract a plugin says it works with is what a campus looks at, not the version of the crate.
- Consequences:
  - The tests of a plugin compile it to WebAssembly first: the first one takes a few minutes, with the engine of the campus, and the next ones a few seconds.
  - The pipeline needs the target `wasm32-unknown-unknown`. The images of the server do not.
  - Other languages are possible with the interfaces alone; their plugins are packed with the same format. A kit for another one is written when somebody needs it.
- Affected artifacts: `crates/sdk`, `crates/sdk-tools`, `tools/kampus`, `samples/plugins`, `crates/plugin-host/src/harness`, the [plugin SDK](../../03-design/sdk/README.md), the use case [buildPlugin](../../01-requirements/use-cases/buildPlugin/README.md).
- Refines: DEC-067, DEC-068, DEC-096.
