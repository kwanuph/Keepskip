// node ui/build.mjs : 화면 코드를 한 파일로 묶어 서체와 그림과 함께 dist에 둔다.
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
const here = dirname(fileURLToPath(import.meta.url)), out = join(here, '..', 'dist'), read = f => readFileSync(join(here, f), 'utf8');
const parts = ['engine', 'slab', 'base', 'load', 'pages', 'guide', 'table', 'show', 'sort', 'files', 'first', 'input'];
rmSync(out, { recursive: true, force: true }); mkdirSync(out);
writeFileSync(join(out, 'app.js'), `(() => {\n'use strict';\nconst WORD = ${JSON.stringify(read('logo/word.svg'))};\n${parts.map(f => read(f + '.js')).join('\n')}\n})();\n`);
for (const f of ['index.html', 'app.css', 'fonts', 'demo', 'load', 'logo']) cpSync(join(here, f), join(out, f), { recursive: true });
