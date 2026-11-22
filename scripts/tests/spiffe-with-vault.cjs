// Mocked-local tests; no Vault or SPIRE requests and no real credentials used.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const net = require('node:net');
const { spawnSync } = require('node:child_process');
const root = path.resolve(__dirname, '../..');
const launcher = process.argv[2] || path.join(root, 'scripts/spiffe/with-vault.sh');
const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'spiffe-launch-'));
const socket = path.join(temp, 'agent.sock');
const calls = path.join(temp, 'calls.jsonl');
const fake = path.join(temp, 'fake codetether');
fs.copyFileSync(path.join(__dirname, 'fixtures/spiffe-codetether.cjs'), fake);
fs.chmodSync(fake, 0o700);
const endpoint = net.createServer();
endpoint.listen(socket, () => {
  try {
    const base = { PATH: process.env.PATH, HOME: temp, CODETETHER_BIN: fake,
      TEST_CALLS: calls, VAULT_SPIFFE_SOCKET: `unix://${socket}`,
      VAULT_TOKEN: 'dummy-stale-token', VAULT_TOKEN_FILE: '/unused',
      VAULT_ROLE: 'wrong-role', VAULT_SPIFFE_SVID_FILE: '/unused',
      VAULT_AUTH_METHOD: 'approle', CODETETHER_VAULT_SOURCE: 'saved' };
    function run(overrides = {}, args = ['tui', '--session', 'id with spaces']) {
      fs.writeFileSync(calls, '');
      const result = spawnSync('bash', [launcher, ...args],
        { env: { ...base, ...overrides }, encoding: 'utf8', timeout: 10000 });
      if (result.error) throw result.error;
      assert(!result.stderr.includes('dummy-stale-token'));
      return { ...result, calls: fs.readFileSync(calls, 'utf8').trim().split('\n').filter(Boolean) };
    }
    let result = run();
    assert.equal(result.status, 0, result.stderr);
    let value = JSON.parse(result.stdout);
    assert.deepEqual(value.args, ['tui', '--session', 'id with spaces']);
    assert.equal(value.method, 'spiffe');
    assert.equal(value.source, 'env');
    assert.equal(value.domain, 'codetether.io');
    assert.equal(value.role, 'codetether-agent');
    assert.equal(value.stalePresent, false);
    assert.equal(result.calls.length, 2);
    assert(result.stderr.includes('no migration performed'));
    result = run({ TEST_DOMAIN: 'codetether.run', VAULT_SPIFFE_TRUST_DOMAIN: 'codetether.run',
      VAULT_SPIFFE_ROLE: 'custom-role', VAULT_ADDR: 'https://vault.example.test' }, ['--', '--version']);
    assert.equal(result.status, 0, result.stderr);
    value = JSON.parse(result.stdout);
    assert.deepEqual(value.args, ['--version']);
    assert.equal(value.role, 'custom-role');
    assert.equal(value.address, 'https://vault.example.test');
    assert(!result.stderr.includes('no migration performed'));
    for (const override of [{ VAULT_SPIFFE_TRUST_DOMAIN: 'codetether.run' },
      { VAULT_SPIFFE_ID: 'spiffe://codetether.io/other' }, { TEST_INSPECT_FAIL: '1' },
      { TEST_UNSYNCED: '1' }, { TEST_BAD_JSON: '1' }]) {
      result = run(override);
      assert.notEqual(result.status, 0);
      assert.equal(result.calls.length, 1, 'must not launch after failed inspection');
    }
    result = run({ VAULT_SPIFFE_SOCKET: `unix://${temp}/missing.sock` });
    assert.notEqual(result.status, 0);
    assert.equal(result.calls.length, 0);
    result = run({ TEST_EXIT: '17' });
    assert.equal(result.status, 17, 'must preserve command exit code');
    result = run({}, ['--help']);
    assert.equal(result.status, 0);
    assert.equal(result.calls.length, 0);
    console.log('mocked local: SPIFFE launcher checks passed');
    endpoint.close(() => fs.rmSync(temp, { recursive: true, force: true }));
  } catch (error) {
    console.error(`Fixture evidence retained at ${temp}`);
    console.error(error);
    endpoint.close(); process.exitCode = 1;
  }
});