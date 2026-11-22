// Fixture only: JSON-lines MCP server with predictable tools and resources.
const readline = require('node:readline');
const input = readline.createInterface({ input: process.stdin });
input.on('line', line => {
  const req = JSON.parse(line);
  if (req.id === undefined) return;
  let result;
  switch (req.method) {
    case 'initialize':
      result = { protocolVersion: req.params.protocolVersion,
        capabilities: { tools: {}, resources: {} }, serverInfo: { name: 'fixture', version: '1' } };
      break;
    case 'tools/list': result = { tools: [{ name: 'echo', description: 'Echo arguments',
      inputSchema: { type: 'object' } }] }; break;
    case 'tools/call': result = { content: [{ type: 'text',
      text: JSON.stringify({ argv: process.argv.slice(2), input: req.params.arguments }) }] }; break;
    case 'resources/list': result = { resources: [] }; break;
    default:
      process.stdout.write(JSON.stringify({ jsonrpc: '2.0', id: req.id,
        error: { code: -32601, message: 'Unknown method' } }) + '\n'); return;
  }
  process.stdout.write(JSON.stringify({ jsonrpc: '2.0', id: req.id, result }) + '\n');
});