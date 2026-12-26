// 켜 둔 앱의 단추를 이름으로 누르고 화면을 찍는다. osascript -l JavaScript look.js <pid> <찍을 폴더> <단추 이름>...
function run([pid, dir, ...names]) {
  const me = Application.currentApplication(); me.includeStandardAdditions = true;
  const app = Application('System Events').processes.whose({ unixId: Number(pid) })[0], log = [];
  const shot = n => me.doShellScript(`screencapture -x '${dir}/${n}.png'`), read = f => { try { return String(f() || ''); } catch { return ''; } };
  const walk = (e, see, d = 0) => { if (see(e) || d > 30) return true; let l = []; try { l = e.uiElements(); } catch {} return l.some(c => walk(c, see, d + 1)); };
  const title = e => [() => e.title(), () => e.description(), () => e.name()].map(read).find(Boolean) || '';
  app.frontmost = true; delay(1); shot('0');
  names.forEach((name, i) => {
    let hit = null; for (let k = 0; k < 8 && !hit; k++) { walk(app.windows[0], e => read(() => e.role()) === 'AXButton' && title(e).includes(name) && !!(hit = e)); if (!hit) delay(1); }
    if (hit) hit.actions['AXPress'].perform(); log.push(`${hit ? '누름' : '없음'} ${name}`); delay(3); shot(i + 1);
  });
  return log.join('\n');
}
