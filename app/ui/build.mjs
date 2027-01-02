// node ui/build.mjs: bundles the UI into one file and puts it in dist with the fonts and images
import { spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
const here = dirname(fileURLToPath(import.meta.url)), out = join(here, '..', 'dist'), read = f => readFileSync(join(here, f), 'utf8');
const parts = ['engine', 'slab', 'lang', 'base', 'wait', 'mode', 'bead', 'glass', 'tiles', 'load', 'scene', 'pages', 'guide', 'table', 'phone', 'drop', 'show', 'sort', 'tour', 'play', 'files', 'real', 'auto', 'flow', 'dirs', 'view', 'manage', 'update', 'prefs', 'first', 'touch', 'input'];
const code = `const WORD = ${JSON.stringify(read('logo/word.svg'))};\n${parts.map(f => read(f + '.js')).join('\n')}`;
// All files share one scope, so names must be unique. Duplicate functions don't raise an error in a script, so parse it as a module to catch them.
const trial = join(tmpdir(), `keepskip-${process.pid}.mjs`); writeFileSync(trial, code); const { status, stderr } = spawnSync(process.execPath, ['--check', trial], { encoding: 'utf8' }); rmSync(trial); if (status) { console.error(stderr); process.exit(1); }
rmSync(out, { recursive: true, force: true }); mkdirSync(out);
writeFileSync(join(out, 'app.js'), `(() => {\n'use strict';\n${code}\n})();\n`);
for (const f of ['index.html', 'app.css', 'credits.txt', 'fonts', 'load', 'logo']) cpSync(join(here, f), join(out, f), { recursive: true, filter: p => !p.endsWith('OFL.txt') });
writeFileSync(join(out, 'app.css'), read('app.css').replaceAll(':hover', ':where(.mouse *):hover')); // After a tap, a phone keeps :hover on what was tapped, so it only counts while a mouse is used (see touch.js)
mkdirSync(join(out, 'lang')); for (const f of readdirSync(join(here, 'lang'))) writeFileSync(join(out, 'lang', f), JSON.stringify(JSON.parse(read('lang/' + f)))); // Only the chosen language is loaded
