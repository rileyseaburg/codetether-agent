// Authorized Apple provisioning session access. Secrets never reach stdout/stderr.
import { execFileSync } from 'node:child_process';
import { pbkdf2Sync, createDecipheriv, createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { homedir } from 'node:os';

const TEAM = 'J9YRM3U37D';
const BUNDLE = 'run.codetether.ios';
const APP = 'PQ9Z4R9CUL';
const emit = value => console.log(JSON.stringify(value));
const run = (bin, args) => execFileSync(bin, args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], timeout: 15000 });
const cookieJar = new Map();
const csrf = {};
let stage = 'init';
function loadSession() {
  const db = `${homedir()}/Library/Application Support/Google/Chrome/Default/Cookies`;
  stage = 'read_chrome_apple_cookies';
  const rows = JSON.parse(run('/usr/bin/sqlite3', ['-readonly', '-json', db,
    "SELECT host_key,name,value,hex(encrypted_value) AS encrypted FROM cookies WHERE host_key IN ('.apple.com','apple.com','developer.apple.com','.developer.apple.com')"]) || '[]');
  stage = 'read_chrome_safe_storage';
  const password = run('/usr/bin/security', ['find-generic-password', '-s', 'Chrome Safe Storage', '-w']).trimEnd();
  stage = 'decrypt_apple_session';
  const key = pbkdf2Sync(password, 'saltysalt', 1003, 16, 'sha1');
  for (const row of rows) {
    if (!['myacinfo', 'DSESSIONID', 'PHPSESSID'].includes(row.name)) continue;
    let value = row.value;
    if (!value && row.encrypted) {
      const encrypted = Buffer.from(row.encrypted, 'hex');
      if (encrypted.toString('ascii', 0, 3) !== 'v10') throw new Error('unsupported_cookie_encryption');
      const decipher = createDecipheriv('aes-128-cbc', key, Buffer.alloc(16, 32));
      let plain = Buffer.concat([decipher.update(encrypted.subarray(3)), decipher.final()]);
      if (plain.subarray(0, 32).equals(createHash('sha256').update(row.host_key).digest())) plain = plain.subarray(32);
      value = plain.toString('utf8');
    }
    if (value) cookieJar.set(row.name, value);
  }
  if (!cookieJar.has('myacinfo')) throw new Error('missing_developer_session');
}
async function portal(path, fields = {}) {
  const response = await fetch(`https://developer.apple.com/services-account/QH65B2/${path}`, {
    method: 'POST', redirect: 'manual', signal: AbortSignal.timeout(30000),
    headers: { 'Content-Type': 'application/x-www-form-urlencoded', Accept: 'application/json',
      Cookie: [...cookieJar].map(([k,v]) => `${k}=${v}`).join('; '),
      'User-Agent': 'Mozilla/5.0', ...csrf },
    body: new URLSearchParams({teamId: TEAM, ...fields})
  });
  for (const cookie of response.headers.getSetCookie()) {
    const match = cookie.match(/^([^=]+)=([^;]*)/);
    if (match) cookieJar.set(match[1], match[2]);
  }
  for (const name of ['csrf', 'csrf_ts']) if (response.headers.has(name)) csrf[name] = response.headers.get(name);
  const body = await response.text();
  let data;
  try { data = JSON.parse(body); } catch { data = {}; }
  emit({operation: path, http_status: response.status, result_code: data.resultCode ?? null, response_keys: Object.keys(data)});
  if (!response.ok || data.resultCode !== 0) throw new Error('portal_request_rejected');
  return data;
}
try {
  if (process.argv.includes('--unlock')) {
    stage = 'unlock_login_keychain';
    const input = JSON.parse(readFileSync(0, 'utf8'));
    run('/usr/bin/security', ['unlock-keychain', '-p', input.data.data.password, `${homedir()}/Library/Keychains/login.keychain-db`]);
    emit({keychain_unlock: 'succeeded'});
  }
  loadSession();
  stage = 'portal_team_access';
  const teams = await portal('account/listTeams.action');
  const team = teams.teams?.find(t => t.teamId === TEAM);
  if (!team) throw new Error('target_team_not_authorized');
  emit({authorized_team_id: team.teamId, team_name: team.name, role: team.userRoles ?? team.userRole ?? null});
  const app = await portal('account/ios/identifiers/getAppIdDetail.action', {appIdId: APP});
  if (app.appId?.identifier !== BUNDLE) throw new Error('bundle_identity_mismatch');
  emit({app_id: app.appId.appIdId, identifier: app.appId.identifier, app_record_keys: Object.keys(app.appId)});
} catch (error) { emit({status:'blocked', stage, exit_status:error.status ?? null, native_code:error.code ?? null, category: error.message?.match(/^[a-z_]+$/) ? error.message : 'session_access_failed'}); process.exitCode = 1; }