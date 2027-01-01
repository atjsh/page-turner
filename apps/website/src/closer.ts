// A drawing to look at closely. Pressing it makes it larger round the place that was pressed, inside its frame, and again as
// large as the page. The frame scrolls, and the fingers can still spread the whole page. The lines stay sharp.
for (const look of document.querySelectorAll<HTMLElement>('.look')) {
  const sheet = look.firstElementChild!;
  const button = look.parentElement!.querySelector<HTMLButtonElement>('button')!;
  const words = [button.textContent, button.dataset.near!];
  const turn = (x: number, y: number) => {
    const from = sheet.getBoundingClientRect();
    const near = look.classList.toggle('near');
    const to = sheet.getBoundingClientRect();
    look.scrollLeft += to.left + (x - from.left) / from.width * to.width - x;
    look.scrollTop += to.top + (y - from.top) / from.height * to.height - y;
    button.textContent = words[Number(near)];
  };
  look.addEventListener('click', event => turn(event.clientX, event.clientY));
  button.hidden = false;
  button.addEventListener('click', () => {
    const { left, top, width, height } = look.getBoundingClientRect();
    turn(left + width / 2, top + height / 2);
  });
}
