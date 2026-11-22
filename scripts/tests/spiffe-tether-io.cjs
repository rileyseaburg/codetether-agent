// Mocked local terminal/stdio, exit, and signal checks for the TetherScript shim.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const net = require('node:net');
const { spawn, spawnSync } = require('node:child_process');
const root = path.resolve(__dirname, '../..');
const shim = path.join(root, 'scripts/spiffe/with-vault-tether.sh');
const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'spiffe-tether-io-'));
const socket = path.join(temp, 'agent.sock');
const fake = path.join(temp, 'fake-codetether');
fs.copyFileSync(path.join(__dirname, 'fixtures/spiffe-codetether.cjs'), fake);
fs.chmodSync(fake, 0o700);
const env = { PATH: process.env.PATH, HOME: temp, CODETETHER_BIN: fake,
  TEST_CALLS: path.join(temp, 'calls'), VAULT_SPIFFE_SOCKET: `unix://${socket}` };
const endpoint = net.createServer();
function signalCheck() {
  return new Promise((resolve, reject) => {
    const child = spawn('bash', [shim, 'tui'], { env: { ...env, TEST_WAIT: '1' }, cwd: temp });
    let output = '', errors = '', sent = false;
    const timer = setTimeout(() => { child.kill('SIGKILL'); reject(new Error('signal test timed out')); }, 10000);
    child.stderr.on('data', data => errors += data);
    child.stdout.on('data', data => {
      output += data;
      if (!sent && output.includes('"args"')) {
        sent = true;
        child.kill('SIGTERM');
      }
    });
    child.on('error', reject);
    child.on('exit', (code, signal) => {
      clearTimeout(timer);
      try {
        assert(sent, errors);
        assert.equal(signal, null);
        assert.equal(code, 23, errors);
        resolve();
      } catch (error) { reject(error); }
    });
  });
}
endpoint.listen(socket, async () => {
  try {
    const result = spawnSync('bash', [shim, 'auth', 'argument with spaces', '', 'line\nbreak'], {
      env: { ...env, TEST_STDIN: '1' }, cwd: temp, input: 'interactive input\n',
      encoding: 'utf8', timeout: 10000,
    });
    assert.equal(result.status, 0, result.stderr);
    const output = JSON.parse(result.stdout);
    assert.equal(output.stdin, 'interactive input\n');
    assert.equal(output.cwd, temp);
    assert.deepEqual(output.args, ['auth', 'argument with spaces', '', 'line\nbreak']);
    const quote = text => "'" + text.replaceAll("'", "'\\''") + "'";
    const tty = spawnSync('script', ['-qec', `exec bash ${quote(shim)} tui`, '/dev/null'], {
      env, cwd: temp, encoding: 'utf8', timeout: 10000,
    });
    assert.equal(tty.status, 0, tty.stderr);
    assert(tty.stdout.includes('"stdinTTY":true'), tty.stdout);
    assert(tty.stdout.includes('"stdoutTTY":true'), tty.stdout);
    await signalCheck();
    console.log('mocked local: TetherScript launcher stdin, argv, cwd, TTY and SIGTERM checks passed');
    endpoint.close(() => fs.rmSync(temp, { recursive: true, force: true }));
  } catch (error) {
    console.error(`Fixture evidence retained at ${temp}`, error);
    endpoint.close(); process.exitCode = 1;
  }
});
