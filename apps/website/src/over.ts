/** A dialog that covers the whole page in white, and fades in and out. This is how to open it. */
export function over(dialog: HTMLDialogElement, leaving = () => {}) {
  const calm = matchMedia('(prefers-reduced-motion: reduce)');
  const fade = (from: number, to: number) =>
    dialog.animate({ opacity: [from, to] }, { duration: calm.matches ? 0 : 400, easing: 'ease', fill: 'forwards' }).finished;
  const leave = async () => {
    leaving();
    await fade(1, 0);
    dialog.close();
  };
  dialog.querySelector('button')!.addEventListener('click', leave);
  dialog.addEventListener('cancel', event => {
    event.preventDefault();
    leave();
  });
  dialog.addEventListener('close', () => document.documentElement.classList.remove('covered'));
  return () => {
    dialog.showModal();
    document.documentElement.classList.add('covered');
    fade(0, 1);
  };
}

/** Whether a click opens the link here, and not in a new tab. */
export const here = (event: MouseEvent) => !(event.metaKey || event.ctrlKey || event.shiftKey);
