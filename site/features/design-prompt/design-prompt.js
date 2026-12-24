const MAX_GAP_MS = 600;
const RESULT_VISIBLE_MS = 3000;
const DESIGN_URL = new URL('./design.md', import.meta.url);

async function loadDesign() {
  const response = await fetch(DESIGN_URL);
  if (!response.ok) throw new Error(`design.md: HTTP ${response.status}`);
  return new Blob([await response.text()], { type: 'text/plain' });
}

/** Unmarked shortcut of the site owner: two quick presses on the footer icon copy the design prompt. */
export function createDesignPrompt({ translate, root = document }) {
  const status = root.querySelector('[data-design-status]');
  let previousPressAt = -Infinity;
  let hideTimer;

  root.querySelector('[data-design-spot]').addEventListener('click', async ({ timeStamp }) => {
    const isSecond = timeStamp - previousPressAt < MAX_GAP_MS;
    previousPressAt = isSecond ? -Infinity : timeStamp;
    if (!isSecond) return;
    let key = 'design_copied';
    try {
      // The clipboard gets a promise, because Safari forbids writing after an await.
      await navigator.clipboard.write([new ClipboardItem({ 'text/plain': loadDesign() })]);
    } catch (error) {
      console.error(error);
      key = 'design_copy_failed';
    }
    status.textContent = translate(key);
    clearTimeout(hideTimer);
    hideTimer = setTimeout(() => {
      status.textContent = '';
    }, RESULT_VISIBLE_MS);
  });
}
