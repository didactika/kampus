const filters = document.querySelector(".filters");
if (filters) {
  const buttons = [...filters.querySelectorAll("button")];
  const rows = [...document.querySelectorAll("tr[data-state]")];
  filters.hidden = false;
  filters.addEventListener("click", ({ target }) => {
    const chosen = buttons.find((button) => button === target);
    if (!chosen) return;
    for (const button of buttons) button.setAttribute("aria-pressed", String(button === chosen));
    for (const row of rows) row.hidden = chosen.dataset.show !== "" && row.dataset.state !== chosen.dataset.show;
  });
}
