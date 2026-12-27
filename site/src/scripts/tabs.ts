export function connectTabs(
  list: HTMLElement,
  onChange?: (panel: HTMLElement, previous: HTMLElement, direction: number) => void,
) {
  const entries = Array.from(list.querySelectorAll<HTMLButtonElement>('[data-tab]')).flatMap(button => {
    const panel = document.getElementById(button.getAttribute('aria-controls') ?? '');
    return panel ? [{ button, panel }] : [];
  });
  if (!entries.length) return;

  let selected = 0;
  const select = (index: number, focus = false) => {
    const previous = selected;
    selected = index;
    entries.forEach(({ button, panel }, position) => {
      const active = position === index;
      button.setAttribute('aria-selected', String(active));
      button.tabIndex = active ? 0 : -1;
      panel.hidden = !active;
    });
    if (focus) entries[index].button.focus();
    if (index !== previous) {
      onChange?.(entries[index].panel, entries[previous].panel, Math.sign(index - previous));
    }
  };

  entries.forEach(({ button, panel }, index) => {
    button.setAttribute('role', 'tab');
    panel.setAttribute('role', 'tabpanel');
    panel.tabIndex = 0;
    button.addEventListener('click', () => select(index));
    button.addEventListener('keydown', event => {
      const positions: Record<string, number | undefined> = {
        ArrowLeft: (index + entries.length - 1) % entries.length,
        ArrowRight: (index + 1) % entries.length,
        Home: 0,
        End: entries.length - 1,
      };
      const next = positions[event.key];
      if (next === undefined) return;
      event.preventDefault();
      select(next, true);
    });
  });
  list.setAttribute('role', 'tablist');
  select(0);
  list.hidden = false;
}
