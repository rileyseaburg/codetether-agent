#!/usr/bin/env node
// Test double: emits only fixture identity data and non-secret environment fields.
const fs = require('node:fs');
const args = process.argv.slice(2);
fs.appendFileSync(process.env.TEST_CALLS, JSON.stringify(args) + '\n');
if (args[0] === 'vault' && args[1] === 'spiffe') {
  if (process.env.TEST_INSPECT_FAIL) process.exit(9);
  if (process.env.TEST_BAD_JSON) { console.log('invalid JSON'); process.exit(0); }
  const domain = process.env.TEST_DOMAIN || 'codetether.io';
  console.log(JSON.stringify({
    trust_domain: domain, spiffe_id: `spiffe://${domain}/dev/hosts/test/agent`,
    source: 'spire_workload_api', bundle_synced: !process.env.TEST_UNSYNCED,
    bundle_trust_domains: [domain],
  }));
} else {
  const stdin = process.env.TEST_STDIN ? fs.readFileSync(0, 'utf8') : null;
  console.log(JSON.stringify({
    stdin, stdinTTY: !!process.stdin.isTTY, stdoutTTY: !!process.stdout.isTTY,
    cwd: process.cwd(),
    args, method: process.env.VAULT_AUTH_METHOD, source: process.env.CODETETHER_VAULT_SOURCE,
    domain: process.env.VAULT_SPIFFE_TRUST_DOMAIN, identity: process.env.VAULT_SPIFFE_ID,
    role: process.env.VAULT_SPIFFE_ROLE, address: process.env.VAULT_ADDR,
    socket: process.env.VAULT_SPIFFE_SOCKET,
    stalePresent: ['VAULT_TOKEN', 'VAULT_TOKEN_FILE', 'VAULT_ROLE', 'VAULT_SPIFFE_SVID_FILE']
      .some(key => key in process.env),
  }));
  process.exitCode = Number(process.env.TEST_EXIT || 0);
  if (process.env.TEST_WAIT) {
    process.on('SIGTERM', () => process.exit(23));
    setInterval(() => {}, 1000);
  }
}