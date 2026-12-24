const FIELDS = {
  '/start': 'mint',
  '/info_user': 'peach',
  '/language': 'mint',
  '/help': 'cream-field',
  '/random_number': 'ochre',
  '/random_choice': 'pink',
  '/test': 'cream-field',
};
const MAX_LETTERS = 24;

/** Shows the short answer of the bot in giant clay letters and gives the page the colour of the command. */
export function createAnswer({ root, field }) {
  function fit() {
    if (!root.children.length) return;
    const rows = root.children.length;
    root.style.fontSize = '100px';
    const width = Math.max(...[...root.children].map((row) => row.getBoundingClientRect().width));
    const byWidth = (root.clientWidth / width) * 100;
    const narrow = window.innerWidth <= 860;
    const height = narrow ? 250 : Math.max(280, Math.min(window.innerHeight - 330, 540));
    root.style.fontSize = `${Math.floor(Math.min(byWidth, height / (rows * 0.84), narrow ? 170 : 260))}px`;
  }

  document.fonts?.ready.then(fit);
  window.addEventListener('resize', fit);

  return {
    show({ command, answer }) {
      field.style.setProperty('--field', `var(--${FIELDS[command]})`);
      if (!answer) return;
      const text = [...answer].length > MAX_LETTERS ? `${[...answer].slice(0, MAX_LETTERS - 1).join('')}…` : answer;
      // A long number reads better in groups of three.
      const rows = /^\d{7,9}$/.test(text) ? text.match(/\d{1,3}/g) : [text];
      root.classList.remove('answer--enter');
      root.replaceChildren(
        ...rows.map((row) => {
          const line = document.createElement('span');
          line.textContent = row;
          return line;
        }),
      );
      fit();
      root.classList.add('answer--enter');
    },
  };
}
