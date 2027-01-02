"""Discriminated output metadata for the consolidated Unraid MCP tool.

FastMCP already wraps raw results in {"result": ...}. Keep that payload and
the original text blocks intact, adding action identifiers for discovery and
machine-readable dispatch. Unknown upstream fields remain allowed.
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Any

from fastmcp.server.middleware.middleware import Middleware


if TYPE_CHECKING:
    import mcp.types as mt
    from fastmcp.server.middleware.middleware import CallNext, MiddlewareContext
    from fastmcp.tools.base import ToolResult

_PAGE: dict[str, Any] = {
    "type": "object",
    "properties": {
        "returned": {"type": "integer"},
        "total": {"type": "integer"},
        "truncated": {"type": "boolean"},
        "hint": {"type": "string"},
    },
}
_LIST_ROOTS = {
    ("disk", "shares"): "shares",
    ("disk", "disks"): "disks",
    ("disk", "log_files"): "log_files",
    ("docker", "list"): "containers",
    ("docker", "ports"): "bindings",
    ("docker", "networks"): "networks",
    ("docker", "check_updates"): "updates",
    ("vm", "list"): "vms",
    ("notification", "list"): "notifications",
    ("rclone", "list"): "remotes",
    ("key", "list"): "keys",
    ("key", "possible_roles"): "roles",
    ("key", "possible_permissions"): "permissions",
    ("key", "auth_actions"): "actions",
    ("key", "permissions_for_roles"): "permissions",
    ("key", "preview_permissions"): "permissions",
    ("oidc", "providers"): "providers",
    ("oidc", "public_providers"): "providers",
}


def result_shape(action: str, subaction: str | None) -> dict[str, Any]:
    if action == "help":
        return {"type": "string", "description": "Markdown action and parameter reference."}
    # Handlers can return native dictionaries (including different upstream
    # versions) or human-readable strings. Document tested projection fields
    # without assuming unverified GraphQL subtrees are always present.
    properties: dict[str, Any] = {"page": _PAGE}
    root = _LIST_ROOTS.get((action, subaction))
    if root:
        properties[root] = {"type": "array", "items": {}}
    if action in {"array", "live", "notification", "vm", "plugin", "rclone", "setting"}:
        properties.update({"subaction": {"type": "string"}, "data": {}})
    if action == "live":
        properties["source"] = {"type": "string"}
    return {
        "anyOf": [
            {"type": "object", "properties": properties},
            {"type": "string"},
        ],
        "description": f"Native response for {action}/{subaction}.",
    }


def output_schema(registry: dict[str, frozenset[str]]) -> dict[str, Any]:
    cases = [
        {
            "properties": {
                "action": {"const": action},
                "subaction": {"const": subaction},
                "truncated": {"const": False},
                "result": result_shape(action, subaction),
            },
            "required": ["action", "subaction", "truncated", "result"],
        }
        for action, subactions in registry.items()
        for subaction in sorted(subactions) or [None]
    ]
    cases.append(
        {
            "properties": {
                "action": {"enum": sorted(registry)},
                "subaction": {"type": ["string", "null"]},
                "truncated": {"const": True},
                "result": {
                    "type": "object",
                    "properties": {
                        "error": {"const": "response_truncated"},
                        "truncated": {"const": True},
                        "original_bytes": {"type": "integer"},
                        "limit_bytes": {"type": "integer"},
                        "hint": {"type": "string"},
                    },
                    "required": ["error", "truncated", "original_bytes", "limit_bytes", "hint"],
                },
            },
            "required": ["action", "subaction", "truncated", "result"],
        }
    )
    return {
        "type": "object",
        "properties": {
            "result": {"anyOf": [{"type": "object"}, {"type": "string"}]},
            "action": {"type": "string"},
            "subaction": {"type": ["string", "null"]},
            "truncated": {"type": "boolean"},
        },
        "required": ["result", "action", "subaction", "truncated"],
        "oneOf": cases,
        "x-fastmcp-wrap-result": True,
    }


class StructuredUnraidOutputMiddleware(Middleware):
    """Enrich the existing FastMCP wrapper, leaving handler return values intact."""

    async def on_call_tool(
        self,
        context: MiddlewareContext[mt.CallToolRequestParams],
        call_next: CallNext[mt.CallToolRequestParams, ToolResult],
    ) -> ToolResult:
        result = await call_next(context)
        if context.message.name != "unraid" or result.is_error:
            return result
        if result.structured_content is None or "result" not in result.structured_content:
            return result
        args = context.message.arguments or {}
        return result.model_copy(
            update={
                "structured_content": {
                    **result.structured_content,
                    "action": args.get("action"),
                    "subaction": args.get("subaction") or None,
                    "truncated": False,
                },
            }
        )
