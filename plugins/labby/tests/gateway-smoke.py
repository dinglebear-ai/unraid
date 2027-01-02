#!/usr/bin/env python3
"""Opt-in real release smoke against one isolated loopback process and static fixture."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
import urllib.request
import urllib.error

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("binary", type=Path, help="Verified labby 2.11.0 executable")
parser.add_argument("--node-binary", type=Path, help="Optional verified Node 24.24.0 binary for a second fixture")
args = parser.parse_args()
binary = args.binary.resolve(strict=True)
fixture = Path(__file__).with_name("stdio-read-fixture.py").resolve(strict=True)
with tempfile.TemporaryDirectory(prefix="labby-release-smoke-") as raw:
    root = Path(raw)
    home = root / "home"
    home.mkdir(mode=0o700)
    labby_home = home / ".labby"
    labby_home.mkdir(mode=0o700)
    # Remove unrelated server credentials, configuration, profiles and proxy env.
    env = {"PATH": os.environ["PATH"], "HOME": str(home), "LABBY_HOME": str(labby_home),
           "XDG_CACHE_HOME": str(home / ".cache"), "XDG_CONFIG_HOME": str(home / ".config"),
           "XDG_DATA_HOME": str(home / ".local/share"), "LANG": "C.UTF-8"}
    assert subprocess.check_output([binary, "--version"], env=env, text=True).strip() == "labby 2.11.0"
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    url = f"http://127.0.0.1:{port}"
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    # The fixture config declares the server by its documented TOML shape.
    # Exercise Code Mode's read-only discovery and static operation.
    config = (
        "[code_mode]\nenabled=true\n[[upstream]]\nname=\"fixture\"\ncommand=\"/usr/bin/python3\"\nargs=[" +
        json.dumps(str(fixture)) + "]\n")
    if args.node_binary:
        node = args.node_binary.resolve(strict=True)
        assert subprocess.check_output([node, "--version"], env=env, text=True).strip() == "v24.24.0"
        config += ("[[upstream]]\nname=\"node_fixture\"\ncommand=" + json.dumps(str(node)) +
                   "\nargs=[" + json.dumps(str(fixture.with_suffix(".mjs"))) + "]\n")
    labby_home.joinpath("config.toml").write_text(config)

    env["LABBY_MCP_HTTP_HOST"] = "127.0.0.1"
    env["LABBY_MCP_HTTP_PORT"] = str(port)
    env["LABBY_STDIO_SANDBOX_REQUIRED"] = "1"
    with (root / "gateway.log").open("w") as logs:
        subprocess.run([binary, "setup", "--role", "server", "--config-only", "--auth", "bearer",
                        "--host", "127.0.0.1", "--port", str(port), "--no-input", "--json"],
                       env=env, cwd=home, stdout=logs, stderr=logs, check=True, timeout=30)
        # v2.11.0's own native/Incus setup uses this integration hook before
        # owner-authorized operations. config-only alone doesn't initialize
        # the access store in this release.
        subprocess.run([binary, "setup", "--bootstrap-static-owner"], env=env, cwd=home,
                       stdout=logs, stderr=logs, check=True, timeout=30)
        process = subprocess.Popen([binary, "serve", "--host", "127.0.0.1", "--port", str(port)],
                                   env=env, cwd=home, stdout=logs, stderr=logs)
        try:
            for _ in range(60):
                if process.poll() is not None:
                    raise RuntimeError("Gateway exited before readiness")
                try:
                    with opener.open(url + "/ready", timeout=1) as response:
                        if json.load(response).get("status") == "ready":
                            break
                except (OSError, urllib.error.URLError):
                    pass
                time.sleep(0.5)
            else:
                raise RuntimeError("Gateway readiness timed out")
            envfile = labby_home / ".env"
            assert envfile.stat().st_mode & 0o077 == 0
            values = dict(line.split("=", 1) for line in envfile.read_text().splitlines()
                          if "=" in line and not line.startswith("#"))
            token = values["LABBY_MCP_HTTP_TOKEN"].strip("'\"")
            assert len(token) >= 32
            session = {}

            def mcp(method, params=None, ident=1):
                payload = {"jsonrpc": "2.0", "method": method}
                if ident is not None:
                    payload["id"] = ident
                if params is not None:
                    payload["params"] = params
                headers = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream",
                           "Authorization": "Bearer " + token, **session}
                req = urllib.request.Request(url + "/mcp", data=json.dumps(payload).encode(), headers=headers)
                with opener.open(req, timeout=30) as response:
                    sid = response.headers.get("Mcp-Session-Id")
                    if sid:
                        session["Mcp-Session-Id"] = sid
                    if ident is None:
                        return None
                    if "text/event-stream" in response.headers.get("Content-Type", ""):
                        for line in response:
                            if line.startswith(b"data:"):
                                answer = json.loads(line[5:])
                                if answer.get("id") == ident:
                                    return answer["result"]
                        raise RuntimeError("MCP response missing")
                    return json.load(response)["result"]

            init = mcp("initialize", {"protocolVersion": "2025-03-26",
                                       "capabilities": {}, "clientInfo": {"name": "fixture", "version": "1"}})
            session["MCP-Protocol-Version"] = init["protocolVersion"]
            mcp("notifications/initialized", ident=None)
            tested = mcp("tools/call", {"name":"gateway", "arguments":{"action":"gateway.test","params":{"name":"fixture"}}}, 2)
            observation = json.loads(tested["content"][0]["text"])
            assert observation["ok"] and observation["data"]["connected"]
            assert observation["data"]["tool_count"] == 1
            tools = mcp("tools/list", {}, 3)["tools"]
            assert any(t["name"] == "codemode_read" for t in tools)
            code = (
                'async () => { const matches = await codemode.search("read the static fixture marker"); '
                'return {matches, read: await codemode.fixture.read_marker({})}; }'
            )
            result = mcp("tools/call", {"name": "codemode_read", "arguments": {"code": code}}, 4)
            assert "LABBY-STDIO-READ-OK" in json.dumps(result), "Read fixture failed"
            if args.node_binary:
                code = 'async () => { const matches = await codemode.search("static Node fixture marker"); return {matches, read: await codemode.node_fixture.read_marker({})}; }'
                result = mcp("tools/call", {"name": "codemode_read", "arguments": {"code": code}}, 5)
                assert "LABBY-NODE-STDIO-READ-OK" in json.dumps(result), "Node read fixture failed"
            print("Gateway bootstrap, readiness, stdio discovery and read passed")
        except Exception:
            logs.flush()
            for line in (root / "gateway.log").read_text().splitlines():
                if "fixture" in line or "stdio" in line or "sandbox" in line:
                    print(line[:400])
            raise
        finally:
            process.terminate()
            try:
                process.wait(timeout=15)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()
