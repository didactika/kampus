---
id: DEC-099
status: accepted
---

# DEC-099 A link takes a safe list of schemes, and the campus says which sites are shown inside its pages

- Date: 2026-12-24
- Context: A link of a course sends people to an address a teacher wrote, or shows it inside the page. An address may run something in the page of whoever presses it, and a site shown inside a page looks like a part of the campus. The policy of the pages (S-04) lets no other site in.
- Options considered:
  - Add the sites a campus allows to the policy of every page. One header, but every page of the campus would then let them in, and it changes with a setting.
  - Let any site inside, sandboxed. Teachers would not need anybody, and neither would whoever writes a page that looks like the way into the campus.
  - A page of the API for each link, with a policy that lets in its site alone, framed by the page of the activity (chosen).
- Decision:
  - **Schemes.** `https`, `http`, `mailto` and `tel`, without a user or a password in the address. It is checked when it is written and again when it is read, since an import does not pass through the editor.
  - **Sites.** `activity_link.embed_sites` names the sites of a campus, one per line, or a parent with all its subdomains; it is empty from the start and has a permission of its own, only for administrators. A link to another site opens in a new tab, and whoever builds the course is told why. The hosts of the campus itself are refused even when the list names them or their parent: the frame keeps the origin of the site it shows, so a page of the campus could reach the one around it.
  - **The frame.** `GET /api/v1/activity_link/links/{id}/frame` answers a page whose policy lets in the origin of that link and that only the campus may frame. The site inside runs without reaching the page around it.
  - **Nothing of the person travels.** An address is given as it was written: Kampus adds no data of who opens it. A site that needs to know who comes is an integration with its own agreement, not a link.
- Consequences: The policy of the pages of the client is the same for every campus, and for the frame of a link they only frame themselves. A site that refuses to be shown in others stays blank inside, which no page can know, so the way to open it apart is always there.
- Affected artifacts: `crates/activity/plugins/link`, [materials](../../00-domain-model/materials.md), [security review](../security-review.md).
