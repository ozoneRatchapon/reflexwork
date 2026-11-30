// scripts/deploy_agency_preview.sh: a draft agency site goes out only as a stamped preview. With DRY_RUN it builds packs/music-college
// from committed files into a folder and deploys nothing; this checks every page is not indexed and carries the draft banner, the site
// has robots.txt + X-Robots-Tag, no worker config is shipped, and the production branch is refused before anything is built.
// Run: node tests/agency_preview.test.mjs   (needs zsh; skipped where it is not installed)
import { readFileSync, mkdtempSync, readdirSync, existsSync } from 'node:fs';
import { execFileSync, spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const script = join(root, 'scripts/deploy_agency_preview.sh');
let pass = 0, fail = 0;
const check = (name, ok, detail = '') => { console.log((ok ? '✓' : '✗') + ' ' + name + (ok ? '' : `  ← ${detail}`)); ok ? pass++ : fail++; };
if (spawnSync('zsh', ['-c', 'true']).status !== 0) { console.log('- zsh not installed: skipped'); console.log('\n0/0 passed, 0 failed'); process.exit(0); }

const refused = spawnSync('zsh', [script, 'packs/music-college', 'nowhere', 'main'], { cwd: root, encoding: 'utf8' });
check('the production branch is refused', refused.status !== 0 && /never deployed to the production branch/.test(refused.stdout + refused.stderr), refused.stdout + refused.stderr);

const out = join(mkdtempSync(join(tmpdir(), 'rw-preview-')), 'site');
let log = '';
try { log = execFileSync('zsh', [script, 'packs/music-college', 'nowhere'], { cwd: root, encoding: 'utf8', stdio: 'pipe', env: { ...process.env, DRY_RUN: out } }); }
catch (e) { log = String(e.stdout || '') + String(e.stderr || ''); }
const dirty = /ABORT: uncommitted changes/.test(log);
if (dirty) { console.log('- the pack or page has uncommitted changes here: the script refuses (as it should); stamping checks skipped'); }
else {
  check('DRY_RUN builds and deploys nothing', /DRY_RUN: stamped site/.test(log) && !/Deployment complete/.test(log), log.slice(-300));
  const pages = readdirSync(out).filter(f => f.endsWith('.html'));
  const html = f => readFileSync(join(out, f), 'utf8');
  check('every page is marked noindex', pages.length >= 3 && pages.every(f => /<meta name="robots" content="noindex, nofollow">/.test(html(f))), pages.join());
  check('every page with a body shows the draft banner naming the agency', pages.filter(f => /<body/.test(html(f))).every(f => /ฉบับร่างเพื่อสาธิต: ข้อมูลร่างจากเว็บไซต์สาธารณะของวิทยาลัยดุริยางคศิลป์/.test(html(f))));
  check('robots.txt disallows everything', /Disallow: \/\s*$/.test(readFileSync(join(out, 'robots.txt'), 'utf8')));
  check('every response carries X-Robots-Tag', /\/\*\n\s+X-Robots-Tag: noindex, nofollow/.test(readFileSync(join(out, '_headers'), 'utf8')));
  check('no worker config or Graduate School data is shipped', !existsSync(out + '.workers') && !existsSync(join(out, 'programmes.json')) && !existsSync(join(out, 'knowledge')));
}
console.log(`\n${pass}/${pass + fail} passed, ${fail} failed`);
process.exit(fail ? 1 : 0);
