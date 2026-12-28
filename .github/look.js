// 켜 둔 앱의 단추를 이름으로 누르고 화면을 찍는다. osascript -l JavaScript look.js <pid> <찍을 폴더> <할 일>...
// 할 일: 단추 이름, last:단추 이름(이름이 같은 것 가운데 마지막), key:z(Command와 함께), menu:메뉴 이름, ask:macOS가 띄운 창에서 누를 단추
function run([pid, dir, ...steps]) {
  const me = Application.currentApplication(); me.includeStandardAdditions = true;
  const SE = Application('System Events'), app = SE.processes.whose({ unixId: Number(pid) })[0], log = [];
  const shot = n => me.doShellScript(`screencapture -x '${dir}/${n}.png'`), read = f => { try { return String(f() || ''); } catch { return ''; } };
  const walk = (e, see, d = 0) => { if (see(e) || d > 30) return true; let l = []; try { l = e.uiElements(); } catch {} return l.some(c => walk(c, see, d + 1)); };
  const title = e => [() => e.title(), () => e.description(), () => e.name()].map(read).find(Boolean) || '', isBtn = e => ['AXButton', 'AXCheckBox'].includes(read(() => e.role()));
  const find = (name, last) => { let hit = null; walk(app.windows[0], e => { if (isBtn(e) && title(e).includes(name)) { hit = e; return !last; } return false; }); return hit; };
  app.frontmost = true; delay(1); shot('00');
  steps.forEach((step, i) => {
    const [, how, name] = /^(?:(last|key|menu|ask):)?(.*)$/.exec(step); let ok = true;
    if (how === 'key') SE.keystroke(name, { using: 'command down' });
    else if (how === 'ask') { const re = new RegExp(name); ok = false; for (let k = 0; k < 8 && !ok; k++) { for (const p of SE.processes.whose({ name: { _contains: 'NotificationCenter' } })()) for (const w of p.windows()) { const b = w.buttons().filter(b => re.test(title(b))).pop(); if (!b) continue; log.push('  ' + w.staticTexts().map(t => read(() => t.value())).join(' ')); b.click(); ok = true; } delay(1); } }
    else if (how === 'menu') { const m = app.menuBars[0].menuBarItems.byName(name); log.push('  ' + m.menus[0].menuItems.name().filter(Boolean).join(', ')); m.click(); }
    else { let hit = null; for (let k = 0; k < 8 && !(hit = find(name, how === 'last')); k++) delay(1); ok = !!hit; if (hit) hit.actions['AXPress'].perform(); else { const all = []; walk(app.windows[0], e => { if (isBtn(e)) all.push(title(e)); return false; }); log.push('  있는 단추 ' + all.join(' / ')); } }
    log.push(`${ok ? '함' : '없음'} ${step}`); delay(how === 'menu' ? 1 : 2.5); shot(String(i + 1).padStart(2, '0')); if (how === 'menu') { SE.keyCode(53); delay(.5); }
  });
  return log.join('\n');
}
