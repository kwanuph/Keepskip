/* ---------- Time left ---------- */
// PACE is how long things took last time, in milliseconds: one file for most, the whole search for walk and look. It gives an estimate from the first moment.
const PACE = { trash: 14, erase: 5, move: 8, undo: 8, walk: 1500, read: 1.2, same: .8, look: 8000, auto: 3 };
function timer(kind, n = 1) { // Returns a function that takes how much is done, from 0 to 1, and gives the milliseconds left
  const t0 = performance.now(), guess = PACE[kind] * n; let was = -1, low = 0; const left = k => { const run = performance.now() - t0, real = k > 0 ? run / k : 0, v = Math.max(0, (real ? mix(guess, real, clamp(run / 2500, 0, 1) * clamp(k * 5, 0, 1)) : guess) - run); low = k === was ? Math.min(low, v) : v; was = k; return low; }; // While nothing moves, the time left never goes up
  left.end = () => { const v = (performance.now() - t0) / Math.max(1, n); if (n < 8 && !['walk', 'look'].includes(kind) && v > PACE[kind]) return; /* A few files mostly measure the overhead */ PACE[kind] = +mix(PACE[kind], v, .5).toFixed(2); keepSet('pace', JSON.stringify(PACE)); }; return left;
}
const soon = ms => (ms < 900 ? tr('Almost done') : ms < 55e3 ? tr('About {0} second left|About {0} seconds left', ms < 1e4 ? Math.ceil(ms / 1e3) : Math.ceil(ms / 5e3) * 5) : ms < 33e5 ? tr('About {0} minute left|About {0} minutes left', Math.max(1, Math.round(ms / 6e4))) : tr('About {0} hour left|About {0} hours left', Math.round(ms / 36e5)));
const takes = (kind, n) => { const ms = PACE[kind] * n; return ms < 5e3 ? '' : ms < 55e3 ? tr('Takes about {0} seconds', Math.ceil(ms / 5e3) * 5) : tr('Takes about {0} minute|Takes about {0} minutes', Math.max(1, Math.round(ms / 6e4))); }; // Shown before starting, if it takes more than a moment
function reading() { // Reading a location has three steps: looking through folders, reading new files and comparing files of the same size
  const K = ['walk', 'read', 'same']; let at = -1, T = null; const f = ([step, n, all, done]) => { if (step !== at) { T?.end(); at = step; T = timer(K[step], step ? all : 1); } const some = step ? all : n / Math.max(done, .1); return T(done) + K.slice(step + 1).reduce((a, k) => a + PACE[k] * some, 0); }; f.end = () => T?.end(); return f;
}
