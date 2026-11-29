// Renders the Google Play listing graphics into docs/play-store/:
// the feature graphic and phone screenshots (DE and EN).
//
// Needs a local backend with an EMPTY throw-away database (it creates demo
// accounts and posts there) and psql access to it. Never point it at the
// production server.
//
//   API=http://127.0.0.1:18080 PGURL=postgres://yeet:yeet@localhost:5432/yeet_shots \
//     node scripts/build-store-assets.cjs
//
// Screenshots are taken in the Android-app mode (?source=android), so they
// show what the Play app shows.
const { chromium } = require('playwright');
const http = require('http'), fs = require('fs'), path = require('path');
const { execFileSync } = require('child_process');

const API = process.env.API || 'http://127.0.0.1:18080';
const PGURL = process.env.PGURL;
if (!PGURL) { console.error('PGURL is required (throw-away database)'); process.exit(1); }
if (!/127\.0\.0\.1|localhost/.test(API)) { console.error('API must be a local server'); process.exit(1); }
const ROOT = path.join(__dirname, '..');
const OUT = path.join(ROOT, 'docs', 'play-store');
const sql = q => execFileSync('psql', [PGURL, '-X', '-At', '-c', q], { encoding: 'utf8' }).trim();

const DEMO = {
  en: {
    people: [
      ['mara', 'Mara Lindqvist', 'Coffee, trains and field recordings.'],
      ['jonas', 'Jonas Weber', 'Building small things for the web.'],
      ['ines', 'Ines Okafor', 'Radio producer. Always looking for a good story.'],
      ['theo', 'Theo Marchetti', 'Cycling the long way home.'],
    ],
    posts: [
      ['mara', 'First snow on the ridge this morning. Twenty minutes of complete silence before the first train came through. Recorded all of it.'],
      ['jonas', 'Shipped the offline mode. It took three rewrites and one very patient tester. Thank you to everyone who sent bug reports this week.'],
      ['ines', 'New audio story is up: a night shift at the harbour, told by the people who work it. 34 minutes, best with headphones.'],
      ['theo', '112 km, two flat tyres, one perfect sunset. Would do it again tomorrow.'],
      ['mara', 'Question for the room: which sound instantly takes you back to being a kid?'],
    ],
    comments: ['The kettle at my grandmother’s house.', 'Listening tonight. Thank you for this.'],
    me: 'mara',
  },
  de: {
    people: [
      ['mara', 'Mara Lindqvist', 'Kaffee, Züge und Tonaufnahmen von unterwegs.'],
      ['jonas', 'Jonas Weber', 'Baut kleine Dinge fürs Web.'],
      ['ines', 'Ines Okafor', 'Radioproduzentin. Immer auf der Suche nach guten Geschichten.'],
      ['theo', 'Theo Marchetti', 'Fährt mit dem Rad den langen Weg nach Hause.'],
    ],
    posts: [
      ['mara', 'Erster Schnee auf dem Kamm heute Morgen. Zwanzig Minuten völlige Stille, bevor der erste Zug kam. Ich habe alles aufgenommen.'],
      ['jonas', 'Der Offline-Modus ist fertig. Drei Anläufe und ein sehr geduldiger Tester. Danke an alle, die diese Woche Fehler gemeldet haben.'],
      ['ines', 'Neue Audio-Story ist online: eine Nachtschicht im Hafen, erzählt von den Menschen, die dort arbeiten. 34 Minuten, am besten mit Kopfhörern.'],
      ['theo', '112 km, zwei Platten, ein perfekter Sonnenuntergang. Würde ich morgen wieder machen.'],
      ['mara', 'Frage in die Runde: Welches Geräusch versetzt euch sofort in eure Kindheit zurück?'],
    ],
    comments: ['Der Wasserkessel bei meiner Großmutter.', 'Höre ich heute Abend. Danke dafür.'],
    me: 'mara',
  },
};

async function api(method, url, body, token, ip) {
  const r = await fetch(API + url, { method, headers: Object.assign({ 'Content-Type': 'application/json', 'X-Real-IP': ip || '10.1.1.1' }, token ? { Authorization: 'Bearer ' + token } : {}), body: body ? JSON.stringify(body) : undefined });
  const j = await r.json().catch(() => ({}));
  if (!r.ok) throw new Error(method + ' ' + url + ' -> ' + r.status + ' ' + JSON.stringify(j).slice(0, 200));
  return j.data;
}

async function seed(lang) {
  const d = DEMO[lang], tok = {}, pw = 'demo-password-not-secret-1';
  sql("UPDATE posts SET is_removed = TRUE WHERE is_removed = FALSE");
  let n = 0;
  for (const [u, name, bio] of d.people) {
    const email = `${u}.${lang}@demo.invalid`, ip = `10.2.${lang === 'de' ? 1 : 2}.${++n}`;
    await api('POST', '/api/v1/auth/email-register', { email, password: pw, consent: true, age_confirmed: true, username: `${u}_${lang}`, display_name: name }, null, ip);
    sql(`UPDATE users SET email_verified_at = NOW() WHERE email = '${email}'`);
    tok[u] = (await api('POST', '/api/v1/auth/email-login', { email, password: pw }, null, ip)).access_token;
    await api('PATCH', '/api/v1/users/me', { display_name: name, bio }, tok[u]);
  }
  const ids = [];
  for (const [u, text] of d.posts) ids.push(await api('POST', '/api/v1/posts', { content: text }, tok[u]));
  const others = d.people.map(p => p[0]);
  for (let i = 0; i < ids.length; i++) for (const u of others) {
    if (u !== d.posts[i][0] && (i + u.length) % 3 !== 0) await api('POST', `/api/v1/posts/${ids[i]}/like`, null, tok[u]).catch(() => {});
  }
  await api('POST', `/api/v1/posts/${ids[4]}/comments`, { content: d.comments[0] }, tok.jonas);
  await api('POST', `/api/v1/posts/${ids[2]}/comments`, { content: d.comments[1] }, tok.theo);
  // Spread the posts over the last hours so the feed does not read "0s ago".
  const ages = ['3 hours', '2 hours', '47 minutes', '22 minutes', '5 minutes'];
  ids.forEach((id, i) => sql(`UPDATE posts SET created_at = NOW() - interval '${ages[i]}' WHERE id = '${id}'`));
  sql("UPDATE comments SET created_at = NOW() - interval '2 minutes' WHERE created_at > NOW() - interval '1 minute'");
  return { token: tok[d.me] };
}

function serve() {
  return new Promise(res => {
    const srv = http.createServer((q, r) => {
      const u = q.url.split('?')[0];
      if (u.startsWith('/api/')) {
        const p = http.request(API + q.url, { method: q.method, headers: Object.assign({}, q.headers, { host: new URL(API).host }) }, pr => { r.writeHead(pr.statusCode, pr.headers); pr.pipe(r); });
        p.on('error', () => { r.statusCode = 502; r.end(); }); q.pipe(p); return;
      }
      const f = path.join(ROOT, 'frontend', u);
      if (u !== '/' && f.startsWith(path.join(ROOT, 'frontend')) && fs.existsSync(f) && fs.statSync(f).isFile()) {
        r.setHeader('content-type', u.endsWith('.png') ? 'image/png' : u.endsWith('.json') ? 'application/json' : 'text/html'); return r.end(fs.readFileSync(f));
      }
      r.setHeader('content-type', 'text/html'); r.end(fs.readFileSync(path.join(ROOT, 'frontend', 'index.html')));
    }).listen(0, () => res(srv));
  });
}

async function featureGraphic(browser) {
  const p = await browser.newPage({ viewport: { width: 1024, height: 500 }, deviceScaleFactor: 1 });
  await p.setContent(`<html><body style="margin:0;width:1024px;height:500px;background:radial-gradient(900px 500px at 78% 40%,#1b2408 0%,#05060a 62%);font-family:FreeSans,Helvetica,Arial,sans-serif;color:#fff;display:flex;align-items:center">
    <div style="margin-left:84px">
      <div style="display:flex;align-items:center;gap:22px">
        <div style="width:112px;height:112px;border-radius:50%;background:#c6f135;color:#000;font-weight:700;font-size:70px;display:flex;align-items:center;justify-content:center">Y</div>
        <div style="font-size:84px;font-weight:700;letter-spacing:-1px;color:#c6f135">YEET</div>
      </div>
      <div style="font-size:40px;font-weight:700;margin-top:34px;line-height:1.15">Share the moment.</div>
      <div style="font-size:24px;color:#aab0bd;margin-top:14px">24-hour posts · audio stories · live streams · encrypted chats</div>
    </div></body></html>`);
  await p.screenshot({ path: path.join(OUT, 'feature-graphic.png') });
  await p.close();
}

(async () => {
  fs.mkdirSync(OUT, { recursive: true });
  const browser = await chromium.launch();
  await featureGraphic(browser);
  const srv = await serve(); const base = `http://127.0.0.1:${srv.address().port}`;
  for (const lang of ['en', 'de']) {
    const { token } = await seed(lang);
    const dir = path.join(OUT, 'screenshots', lang); fs.mkdirSync(dir, { recursive: true });
    // 360 x 640 at 3x = 1080 x 1920 (9:16), within Play's limits.
    const ctx = await browser.newContext({ viewport: { width: 360, height: 640 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true, locale: lang === 'de' ? 'de-DE' : 'en-US' });
    await ctx.addInitScript(([t, l]) => { localStorage.setItem('yeet_jwt', t); localStorage.setItem('yeet_lang', l); }, [token, lang]);
    const p = await ctx.newPage();
    const shot = async name => { await p.waitForTimeout(900); await p.screenshot({ path: path.join(dir, name) }); console.log(lang, name); };
    await p.goto(base + '/?source=android', { waitUntil: 'load' }); await p.waitForTimeout(2500);
    await shot('1-feed.png');
    await p.evaluate(() => showMyProfile()); await p.waitForTimeout(1500);
    await shot('2-profile.png');
    // A post with its comments opened, scrolled to the top of the screen.
    await p.goto(base + '/?source=android', { waitUntil: 'load' }); await p.waitForTimeout(2500);
    await p.evaluate(() => {
      const btn = document.querySelector('.comment-btn');
      if (btn) { btn.click(); const sec = document.querySelector('[id^="comments-"]'); const card = (sec && sec.parentElement) || btn.parentElement.parentElement; window.scrollTo(0, card.getBoundingClientRect().top + window.scrollY - 70); }
    });
    await p.waitForTimeout(1500);
    await shot('3-comments.png');
    await ctx.close();
    // 4: the welcome screen a new visitor sees
    const c2 = await browser.newContext({ viewport: { width: 360, height: 640 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true, locale: lang === 'de' ? 'de-DE' : 'en-US' });
    await c2.addInitScript(l => { localStorage.setItem('yeet_lang', l); }, lang);
    const p2 = await c2.newPage(); await p2.goto(base + '/?source=android', { waitUntil: 'load' }); await p2.waitForTimeout(2000);
    await p2.screenshot({ path: path.join(dir, '4-welcome.png') }); console.log(lang, '4-welcome.png');
    await c2.close();
  }
  await browser.close(); srv.close();
})().catch(e => { console.error(e); process.exit(1); });
