#!/usr/bin/env python3
"""Tiny, strictly read-only local MCP fixture; no dependencies or external calls."""
import json
import sys

for line in sys.stdin:
    req = json.loads(line)
    if "id" not in req:
        continue
    method = req.get("method")
    result = None
    if method == "initialize":
        result = {"protocolVersion": req["params"]["protocolVersion"],
                  "serverInfo": {"name": "labby-fixture", "version": "1.0"},
                  "capabilities": {"tools": {}}}
    elif method == "tools/list":
        result = {"tools": [{"name": "read_marker", "description": "Read the static fixture marker",
                            "inputSchema": {"type": "object", "properties": {}, "additionalProperties": False},
                            "annotations": {"readOnlyHint": True, "destructiveHint": False}}]}
    elif method == "tools/call" and req.get("params", {}).get("name") == "read_marker":
        result = {"content": [{"type": "text", "text": "LABBY-STDIO-READ-OK"}]}
    elif method == "ping":
        result = {}
    response = {"jsonrpc": "2.0", "id": req["id"]}
    if result is None:
        response["error"] = {"code": -32601, "message": "Method not found"}
    else:
        response["result"] = result
    print(json.dumps(response), flush=True)
