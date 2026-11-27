// Read-only Apple session inspection. Never emits cookie values.
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { homedir } from 'node:os';
const home = homedir();
const safari = `${home}/Library/Containers/com.apple.Safari/Data/Library/Cookies/Cookies.binarycookies`;
try {
  const b = readFileSync(safari);
  if (b.toString('ascii', 0, 4) !== 'cook') throw new Error('format');
  const n = b.readUInt32BE(4);
  let start = 8 + 4 * n;
  const records = [];
  for (let p = 0; p < n; p++) {
    const size = b.readUInt32BE(8 + 4 * p);
    const page = b.subarray(start, start + size);
    start += size;
    const count = page.readUInt32LE(4);
    for (let i = 0; i < count; i++) {
      const off = page.readUInt32LE(8 + 4 * i);
      const c = page.subarray(off, off + page.readUInt32LE(off));
      const str = pos => { const s = c.readUInt32LE(pos); return c.toString('utf8', s, c.indexOf(0, s)); };
      const domain = str(16);
      if (!/(^|\.)apple\.com$/.test(domain)) continue;
      records.push({ domain, name: str(20), expires: new Date((c.readDoubleLE(40) + 978307200) * 1000).toISOString() });
    }
  }
  console.log(JSON.stringify({ browser: 'Safari', apple_cookie_metadata: records }));
} catch { console.log(JSON.stringify({ browser: 'Safari', status: 'unreadable_or_unsupported' })); }
const chrome = `${home}/Library/Application Support/Google/Chrome/Default/Cookies`;
try {
  const result = execFileSync('/usr/bin/sqlite3', ['-readonly', '-json', chrome,
    "SELECT host_key,name,expires_utc FROM cookies WHERE host_key = 'apple.com' OR host_key LIKE '%.apple.com'"], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
  console.log(JSON.stringify({ browser: 'Chrome', apple_cookie_metadata: JSON.parse(result || '[]') }));
} catch { console.log(JSON.stringify({ browser: 'Chrome', status: 'unreadable' })); }
try {
  const s = execFileSync('/usr/bin/security', ['dump-keychain', `${home}/Library/Keychains/login.keychain-db`], {encoding:'utf8',stdio:['ignore','pipe','pipe']});
  const labels = s.split('\n').filter(l => /"(svce|labl)"<blob>=/.test(l) && /Xcode|developer\.apple|idmsa|spaceship|fastlane|Chrome Safe Storage/.test(l));
  console.log(JSON.stringify({relevant_keychain_labels: labels}));
} catch { console.log('{"keychain_metadata":"unavailable"}'); }