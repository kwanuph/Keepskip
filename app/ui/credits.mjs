// node ui/credits.mjs: collects the copyright and license of every font and library into credits.txt. Run it again after changing dependencies.
import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
const here = dirname(fileURLToPath(import.meta.url)), used = new Map(), texts = new Map();
for (const target of ['x86_64-pc-windows-msvc', 'aarch64-apple-darwin']) {
  const m = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--filter-platform', target], { cwd: join(here, '..', 'src-tauri'), maxBuffer: 1e9 })), pack = new Map(m.packages.map(p => [p.id, p])), node = new Map(m.resolve.nodes.map(n => [n.id, n])), todo = [m.resolve.root], seen = new Set();
  while (todo.length) { const id = todo.pop(); if (seen.has(id)) continue; seen.add(id); const p = pack.get(id); if (p.source) used.set(p.name + ' ' + p.version, p); for (const d of node.get(id).deps) if (d.dep_kinds.some(k => k.kind === null)) todo.push(d.pkg); }
}
const read = p => { const dir = dirname(p.manifest_path); return readdirSync(dir).filter(f => /^(licen[sc]e|copying|copyright|unlicense)/i.test(f)).map(f => { try { return readFileSync(join(dir, f), 'utf8').replace(/\r/g, ''); } catch { return ''; } }); };
const KNOWN = [['MIT', /Permission is hereby granted, free of charge/], ['Apache-2.0', /Apache License\s+Version 2\.0/], ['BSD-3-Clause', /Neither the name/], ['MPL-2.0', /Mozilla Public License Version 2\.0/], ['Unicode-3.0', /UNICODE LICENSE V3/], ['Zlib', /This software is provided 'as-is'/]];
const own = p => [...new Set(read(p).join('\n').split('\n').map(l => l.trim()).filter(l => /^(copyright\b.*(\d{4}|\(c\)|©)|©)/i.test(l) && !/\[yyyy\]|copyright (notice|owner|holder|license)/i.test(l)))].slice(0, 4);
const list = [...used.values()].sort((a, b) => a.name.localeCompare(b.name)).map(p => { for (const t of read(p)) for (const [k, re] of KNOWN) if (re.test(t) && p.license.includes(k) && t.length > (texts.get(k)?.length ?? 0) * 1.0001 && t.length < 2e4 && !texts.has(k)) texts.set(k, t.trim()); return [`${p.name} ${p.version}, ${p.license}`, ...own(p)].join('\n'); });
const FONTS = ['SUIT 2.0.5, OFL-1.1\nCopyright © 2022 Sun', 'Pretendard 1.3.9, OFL-1.1\nCopyright © 2023 Kil Hyung-jin', 'Gowun Dodum, OFL-1.1\nCopyright 2021 The Gowun Dodum Project Authors (https://github.com/yangheeryu/Gowun-Dodum)', 'Wanted Sans 1.0.3, OFL-1.1\nCopyright 2024 The Wanted Sans Project Authors (https://github.com/wanteddev/wanted-sans)'];
const ofl = readFileSync(join(here, 'fonts', 'OFL.txt'), 'utf8').replace(/\r/g, '').trim(), tidy = t => t.split(/\n\s*\n/).map(s => s.split('\n').map(l => l.trim()).join(' ').trim()).filter(Boolean).join('\n\n');
writeFileSync(join(here, 'credits.txt'), [`# Fonts\n${FONTS.join('\n\n')}`, `# Libraries\n${list.join('\n\n')}`, 'SQLite, Public Domain', `# OFL-1.1\n${tidy(ofl)}`, ...[...texts].map(([k, t]) => `# ${k}\n${tidy(t)}`)].join('\n\n') + '\n');
console.log(list.length, [...texts].map(([k, t]) => k + ' ' + t.length).join(', '));
