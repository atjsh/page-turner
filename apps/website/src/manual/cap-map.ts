// The map of the keycaps: a press on a key shows its keycap and dims the keys with another one.

/** `show` puts the 3D view of a print into a box. Returns how to close what is open. */
export function capMaps(guide: HTMLElement, show: (box: HTMLElement) => void, hide: () => void) {
  let open: { map: HTMLElement; key: Element } | undefined;

  /** The facts of the keycap of this key. */
  function tell(map: HTMLElement, key: SVGElement) {
    const { cap, long } = key.dataset;
    for (const section of map.querySelectorAll('section')) section.hidden = section.dataset.cap !== cap;
    const section = map.querySelector<HTMLElement>('section:not([hidden])')!;
    section.querySelector('h4 kbd')!.textContent = key.getAttribute('aria-label');
    section.querySelector('.long')!.textContent = long!;
    return section;
  }

  function close() {
    if (!open) return;
    const { map } = open;
    open = undefined;
    map.classList.remove('open');
    for (const key of map.querySelectorAll('[data-cap].other, [aria-pressed="true"]')) {
      key.classList.remove('other');
      if (key.hasAttribute('aria-pressed')) key.setAttribute('aria-pressed', 'false');
    }
    hide();
  }

  function press(map: HTMLElement, key: SVGElement) {
    if (open?.key === key) return close();
    if (open && open.map !== map) close();
    const before = open?.key.getAttribute('data-cap');
    open = { map, key };
    map.classList.add('open');
    const { cap } = key.dataset;
    for (const other of map.querySelectorAll<SVGElement>('g[data-cap]')) {
      other.classList.toggle('other', other.dataset.cap !== cap);
      other.setAttribute('aria-pressed', String(other === key));
    }
    const section = tell(map, key);
    if (cap === before) return;
    const model = section.querySelector<HTMLElement>('.cap-model')!;
    show(model);
    const behavior = matchMedia('(prefers-reduced-motion: reduce)').matches ? 'instant' : 'smooth';
    // On a phone the keycap lies over the lower part of the screen. Keep the map above it, or at least the key.
    const panel = map.querySelector<HTMLElement>('.cap-panel')!;
    if (getComputedStyle(panel).position !== 'fixed') return model.scrollIntoView({ block: 'nearest', behavior });
    const svg = key.closest('svg')!.getBoundingClientRect(), top = panel.getBoundingClientRect().top - 12;
    const room = Math.min(svg.top - 60, key.getBoundingClientRect().top - 60);
    const by = svg.bottom > top ? Math.max(Math.min(svg.bottom - top, room), key.getBoundingClientRect().bottom - top) : Math.min(0, room);
    if (by) scrollBy({ top: by, behavior });
  }

  for (const map of guide.querySelectorAll<HTMLElement>('.capmap')) {
    map.addEventListener('click', event => {
      const key = (event.target as Element).closest<SVGElement>('g[data-cap]');
      if (key) press(map, key);
      else if ((event.target as Element).closest('.shut')) close();
    });
    map.addEventListener('keydown', event => {
      const key = (event.target as Element).closest<SVGElement>('g[data-cap]');
      if (!key || event.key !== 'Enter' && event.key !== ' ') return;
      event.preventDefault();
      press(map, key);
    });
  }
  addEventListener('click', event => { if (!(event.target as Element).closest('.capmap svg.keys g, .cap-panel')) close(); });
  addEventListener('keydown', event => { if (event.key === 'Escape') close(); });
  return close;
}
