"""The Rust server's MCP contract, read from its source.

The eval stub, the graders and the skill check all use this module, so expected
answers come from the server and never from the skill's own text.
"""

from __future__ import annotations

import json
import re
from dataclasses import dataclass
from pathlib import Path

CRATE = Path(__file__).resolve().parents[2]


@dataclass(frozen=True)
class Contract:
    scopes: dict[str, str]  # action -> "None" | "Read" | "Write" | "Host", in catalog order
    parameters: dict[str, list[str]]
    required: dict[str, list[str]]
    destructive: set[str]
    properties: dict[str, dict]  # parameter -> JSON schema
    cli: list[str]  # first words of `runraid` commands
    local: list[str]  # actions that take no `server`
    host_changes: list[str]  # helper actions that change something

    @property
    def actions(self) -> list[str]:
        return list(self.scopes)

    def is_write(self, action: str) -> bool:
        return self.scopes.get(action) == "Write" or action in self.host_changes

    def tools(self, enabled: list[str], projection: str = "legacy", servers: list[str] | None = None) -> list[dict]:
        """Mirror `projected_tool_definitions` in schemas.rs and `add_server_argument`."""
        tools = self._tools(enabled, projection)
        if not servers:
            return tools
        text = "The Unraid server to use. Only one is configured, so it may be left out."
        if len(servers) > 1:
            text = ("The Unraid server to use. Every action that changes something needs it. "
                    f"Reads without it use {servers[0]}.")
        for tool in tools:
            action = tool["name"].removeprefix("unraid_")
            if action in self.local:
                continue
            tool["inputSchema"]["properties"]["server"] = {"type": "string", "enum": servers, "description": text}
            if len(servers) > 1 and self.is_write(action):
                tool["inputSchema"]["required"] = [*tool["inputSchema"]["required"], "server"]
        return tools

    def _tools(self, enabled: list[str], projection: str) -> list[dict]:
        if projection == "atomic":
            return [self._atomic(action) for action in enabled]
        hint = " Use action=help for documentation." if "help" in enabled else ""
        if any(self.scopes[action] == "Host" for action in enabled):
            hint = " Host helper actions, such as disk_usage, need unraid:host." + hint
        properties = {"action": {"type": "string", "description": "Operation to perform.", "enum": enabled}}
        properties |= self._visible(enabled)
        return [{
            "name": "unraid",
            "description": "Query and manage the Unraid server via its GraphQL API. Read actions need "
                           f"scope unraid:read; mutating actions need unraid:admin.{hint}",
            "inputSchema": {"type": "object", "properties": properties, "required": ["action"]},
        }]

    def _visible(self, enabled: list[str]) -> dict[str, dict]:
        out = {}
        for name, schema in self.properties.items():
            users = [a for a in enabled if name in self.parameters.get(a, [])]
            if users:
                # The server replaces every parameter description with this line.
                out[name] = schema | {"description": f"Parameter for enabled action(s): {', '.join(users)}."}
        return out

    def _atomic(self, action: str) -> dict:
        scope = {"None": "no OAuth scope", "Read": "scope unraid:read", "Write": "scope unraid:admin",
                 "Host": "scope unraid:host"}
        return {
            "name": f"unraid_{action}",
            "description": f"Run the Unraid {action} action. Requires {scope[self.scopes[action]]}. "
                           f'Atomic projection of unraid(action="{action}").',
            "inputSchema": {
                "type": "object",
                "properties": self._visible([action]),
                "required": self.required.get(action, []),
                "additionalProperties": False,
            },
            "annotations": {
                "readOnlyHint": not self.is_write(action),
                "destructiveHint": action in self.destructive,
            },
        }


def _block(source: str, start: str, end: str) -> str:
    begin = source.index(start) + len(start)
    return source[begin:source.index(end, begin)]


def _table(source: str, name: str) -> dict[str, list[str]]:
    body = _block(source, f"const {name}: &[(&str, &[&str])] = &[", "\n];")
    rows = re.findall(r'\(\s*"(\w+)",\s*&\[([^\]]*)\]', body)
    return {action: re.findall(r'"(\w+)"', params) for action, params in rows}


def load(crate: Path = CRATE) -> Contract:
    mcp = crate / "src" / "mcp"
    schemas = (mcp / "schemas.rs").read_text(encoding="utf-8")
    params = (mcp / "action_params.rs").read_text(encoding="utf-8")
    elicitation = (mcp / "elicitation.rs").read_text(encoding="utf-8")

    actions = _block(schemas, "const ACTIONS: &[ActionSpec] = &[", "\n];")
    scopes = dict(re.findall(r'name: "(\w+)",\s*scope: Scope::(\w+)', actions))
    properties = json.loads(
        "{" + _block(schemas, "let mut properties = json!({", "\n    })").replace('"enum": action_names', '"enum": []') + "}"
    )
    del properties["action"]
    selection = (mcp / "server_selection.rs").read_text(encoding="utf-8")
    helper = (mcp / "host_actions.rs").read_text(encoding="utf-8")
    parser = (crate / "src" / "cli" / "parse.rs").read_text(encoding="utf-8")
    contract = Contract(
        scopes=scopes,
        parameters=_table(params, "ACTION_PARAMETERS"),
        required=_table(params, "REQUIRED_ACTION_PARAMETERS"),
        destructive=set(re.findall(r'"(\w+)"', _block(elicitation, "DESTRUCTIVE_ACTIONS: &[&str] = &[", "];"))),
        properties=properties,
        cli=sorted(set(re.findall(r'\[\s*"([a-z][a-z-]*)"', _block(parser, "match rest.as_slice() {", "other => bail!")))),
        local=re.findall(r'"(\w+)"', _block(selection, "LOCAL_ACTIONS: &[&str] = &[", "];")),
        host_changes=re.findall(r'"(\w+)"', _block(helper, "HOST_ACTIONS_THAT_CHANGE: &[&str] = &[", "];")),
    )
    known = set(contract.scopes)
    if not known or not (set(contract.parameters) | set(contract.required) | contract.destructive) <= known:
        raise ValueError("could not read the action catalog; the layout of src/mcp changed")
    return contract
