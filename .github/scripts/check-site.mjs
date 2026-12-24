// Static site check: JavaScript syntax and local file references in HTML.
// Usage: node .github/scripts/check-site.mjs  (run from the repository root, no dependencies)
import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join, dirname, relative, sep } from 'node:path';

const root = process.cwd();
const skipDirs = new Set(['.git', 'node_modules', 'dist', 'build', 'target', '.wrangler']);
const files = [];
(function walk(dir) {
	for (const name of readdirSync(dir)) {
		const path = join(dir, name);
		if (statSync(path).isDirectory()) {
			if (!skipDirs.has(name)) walk(path);
		} else files.push(path);
	}
})(root);

const errors = [];
const show = (path) => relative(root, path).split(sep).join('/');

for (const file of files.filter((f) => /\.(m?js)$/.test(f))) {
	try {
		execFileSync(process.execPath, ['--check', file], { stdio: 'pipe' });
	} catch (error) {
		errors.push(`${show(file)}: syntax error\n${String(error.stderr).trim()}`);
	}
}

const attr = /\s(?:src|href)\s*=\s*["']([^"']+)["']/gi;
// Only pages in the repository root are published; templates and archives in subfolders are skipped.
const pages = files.filter((f) => f.endsWith('.html') && dirname(f) === root);
for (const file of pages) {
	const html = readFileSync(file, 'utf8').replace(/<!--[\s\S]*?-->/g, '');
	for (const [, raw] of html.matchAll(attr)) {
		if (/^([a-z][a-z0-9+.-]*:|\/\/|#|\$\{)/i.test(raw)) continue;
		const clean = decodeURI(raw.split(/[?#]/)[0]);
		if (!clean) continue;
		const target = clean.startsWith('/') ? join(root, clean) : join(dirname(file), clean);
		const ok = existsSync(target) && (statSync(target).isFile() || existsSync(join(target, 'index.html')));
		if (!ok) errors.push(`${show(file)}: missing local file "${raw}"`);
	}
}

if (errors.length) {
	console.error(errors.join('\n'));
	process.exit(1);
}
console.log(`OK: ${files.filter((f) => /\.(m?js)$/.test(f)).length} scripts, ${pages.length} HTML pages checked`);
