// Strictly read-only fixture, built-in Node modules only.
import {createInterface} from 'node:readline';
const input = createInterface({input: process.stdin});
for await (const line of input) {
  const req = JSON.parse(line);
  if (req.id === undefined) continue;
  let result;
  if (req.method === 'initialize') {
    result = {protocolVersion:req.params.protocolVersion, serverInfo:{name:'node-fixture',version:'1.0'}, capabilities:{tools:{}}};
  } else if (req.method === 'tools/list') {
    result = {tools:[{name:'read_marker',description:'Read the static Node fixture marker',
      inputSchema:{type:'object',properties:{},additionalProperties:false},
      annotations:{readOnlyHint:true,destructiveHint:false}}]};
  } else if (req.method === 'tools/call' && req.params?.name === 'read_marker') {
    result = {content:[{type:'text',text:'LABBY-NODE-STDIO-READ-OK'}]};
  } else if (req.method === 'ping') {
    result = {};
  }
  const response = {jsonrpc:'2.0',id:req.id};
  if (result === undefined) response.error = {code:-32601,message:'Method not found'};
  else response.result = result;
  process.stdout.write(JSON.stringify(response)+'\n');
}
