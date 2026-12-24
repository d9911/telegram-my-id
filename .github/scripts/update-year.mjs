// Updates the last year of the project ("2021–2026") in the README files and in the HTML fallback.
// The live footer takes the year from the browser and does not depend on this script.
// Usage: node .github/scripts/update-year.mjs [year]  (run from the repository root, no dependencies)
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';

const year = process.argv[2] ?? String(new Date().getUTCFullYear());
if (!/^20\d\d$/.test(year)) throw new Error(`Invalid year: ${year}`);

const readmes = ['.', 'docs'].flatMap((dir) =>
  existsSync(dir)
    ? readdirSync(dir)
        .filter((name) => /^README(\.\w+)?\.md$/.test(name))
        .map((name) => `${dir}/${name}`)
    : [],
);
const pages = ['index.html', 'src/index.html'].filter((path) => existsSync(path));

function update(path, replacements) {
  const before = readFileSync(path, 'utf8');
  const after = replacements.reduce((text, [pattern, replacement]) => text.replace(pattern, replacement), before);
  if (after === before) return;
  writeFileSync(path, after);
  console.log(`${path}: ${year}`);
}

for (const path of readmes) {
  update(path, [[/^(Denis Gutsuliak .*\b\d{4}–)\d{4}\b/gm, (_, start) => start + year]]);
}
for (const path of pages) {
  update(path, [
    [/(<time datetime=")\d{4}(" data-current-year>)\d{4}/g, (_, start, end) => start + year + end + year],
    [/(data-i18n="footer_copyright">© \d{4}–)\d{4}/g, (_, start) => start + year],
  ]);
}
