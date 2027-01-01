/* ---------- New versions ---------- */
// Asks GitHub for the number of the latest version once a day. Nothing about this computer or its files is sent, and nothing is installed without asking.
const NEWEST = 'https://api.github.com/repos/kwanuph/Keepskip/releases/latest';
const later2 = (a, b) => { const [x, y] = [a, b].map(v => String(v).split('.').map(Number)); for (let i = 0; i < 3; i++) if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) > (y[i] || 0); return false; }; // Whether version a is newer than b
function heedNew(v) { S.newer = v?.v && later2(v.v, B.version) ? v : null; }
async function askNew() { // Returns whether the answer came
  try {
    const r = await fetch(NEWEST, { headers: { Accept: 'application/vnd.github+json' }, cache: 'no-store', credentials: 'omit', referrerPolicy: 'no-referrer' }); if (!r.ok) throw new Error(r.status); const j = await r.json(), end = B.os === 'win' ? '_x64-setup.exe' : '_universal.dmg', was = S.newer?.v;
    heedNew({ v: j.tag_name.replace(/^v/, ''), page: j.html_url, file: (j.assets || []).find(a => a.name.endsWith(end))?.browser_download_url || j.html_url }); keepSet('newest', S.newer ? JSON.stringify(S.newer) : ''); keepSet('asked', Date.now()); if (S.newer?.v !== was && (S.view === 'all' || S.view === 'src') && !dn) draw(); return true;
  } catch (e) { console.warn('Could not check for a new version', e); return false; }
}
const news = asked => { if (!IOS && /* The App Store updates it there */ OPT.news === '1' && !B.test && Date.now() - (asked || 0) > DAY) setTimeout(askNew, 4000); };
act.update = () => {
  const n = S.newer; if (!n) return; const old = $('.sheet', stage), e = over(old, sheet('fate', tr('Update to version {0}', esc(n.v)), `<p class="say">${B.os === 'win' ? tr('You’re using version {0}. Download the setup file and open it to update. Your folders and sorting are kept.', esc(B.version)) : tr('You’re using version {0}. Download the disk image, open it and replace Keepskip in Applications. Your folders and sorting are kept.', esc(B.version))}</p><div class="two"><button class="btn" data-page>${tr('What’s new')}</button><button class="btn pri" data-file>${tr('Download')}</button></div>`));
  e.addEventListener('click', async x => { const d = x.target.closest('button')?.dataset; if (d?.page == null && d?.file == null) return; try { S.told = await call('visit', { url: d.file != null ? n.file : n.page }); if (d.file != null) e.remove(); } catch { toast(tr('Couldn’t open the browser'), true); } });
};
