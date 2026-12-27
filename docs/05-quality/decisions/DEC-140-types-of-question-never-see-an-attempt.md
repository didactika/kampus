---
id: DEC-140
status: accepted
---

# DEC-140 A type of question never sees an attempt

- Date: 2026-12-25
- Context: The question bank needs several types of question, and others will want their own. A type knows the right answer. If each one also drew the question and read what was answered, each would be one more place where the right answer could reach whoever is being asked, in a name, an order or a hidden field.
- Options considered:
  - A type that draws its question and reads the form it drew. It is the most free, and each type has to be trusted, one by one, not to tell anything and not to put anything harmful in the page.
  - One table and one page for each type, inside the quiz. Nobody else could add one.
  - A type that says what its questions are made of with a few typed parts, and grades an answer given in the same terms (chosen).
- Decision:
  - A type declares its definition, its texts, its parts, its right answer and how it grades. They are functions of data: no database, no page, no person, no attempt.
  - The core draws the parts, mixes the choices and names them anew for each attempt, checks that an answer fits them and gives it back to the type with its own names. What somebody who answers receives is made in one place, whatever the type.
  - Each text of a question says when it may be read, and the same goes for its files.
  - What a type says of an answer speaks of what was answered only; the right answer is asked for apart.
  - The parts are few: to choose, to write, a number, to pair. A type that needs another one asks for it to be added to the contract, where every type gains it.
- Consequences: A type is small and easy to test. One that needs its own way to answer, such as a drawing, cannot be written until the contract has a part for it. Since everything is data, an installable plugin could give a type later without changing what there is.
- Affected artifacts: `kampus-question`, `Module.question_types`, [question plugins](../../03-design/plugins/question.md).
