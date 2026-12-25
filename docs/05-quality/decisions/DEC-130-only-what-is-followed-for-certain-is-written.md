---
id: DEC-130
status: accepted
---

# DEC-130 A function of a plugin is written only when each value in it is followed for certain

- Date: 2026-12-25
- Context: `moodle2kampus` promises that a function it writes whole does what the function of the plugin did. Whole functions of real plugins read against their originals showed that some built and did something else: a value changed in a loop was read as it was before it, and an instant that is 0 there was told apart from one that is not there. A list of steps the converter must not write only catches the faults that somebody has seen already.
- Options considered:
  - Correct each fault when it is found: the next one is found by whoever uses the plugin.
  - Write everything and mark what is doubtful: whoever converts a plugin reads that a function is whole and does not look at it.
  - A list of what is understood, and stop at anything else (chosen).
- Decision:
  - The converter follows what each name holds after each branch, each turn of a loop and each way out. Where two ways meet, a name keeps only what all of them agree on; the rest is not known, and a function that reads it stops there.
  - What a loop, a branch, an attempt or a reference gives to a name goes on after it only by a rule that proves it. The same for an object that two names may hold, and for what an expression changes in its middle.
  - Nothing, no, zero, an empty text and `"0"` are different things. A comparison goes through a rule for the type of the value and for how it may be without one, or the function stops.
  - A set of invented functions, each with one thing that is easy to get wrong, stays in the repository. Each one either stops or gives, when it runs, the values worked out by hand.
  - The way to know whether the converter is right is to read samples of whole functions of many plugins against their originals, not to count how many build. Each fault found is corrected for all that are like it, and a new sample is taken.
- Consequences: Fewer functions are written whole. Whole still means "as far as the converter knows", so a person reads the whole ones too, and the report and the guide say so.
- Affected artifacts: `tools/moodle2kampus/src/logic`, `tools/moodle2kampus/tests/fixtures/local_traps`, [the logic of a plugin](../../03-design/moodle2kampus/logic.md).
