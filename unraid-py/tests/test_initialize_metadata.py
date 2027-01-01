"""Verify metadata advertised through the actual MCP handshake."""

import json
from pathlib import Path

import pytest
from fastmcp import Client

from unraid_mcp.server import create_app


@pytest.mark.asyncio
async def test_initialize_metadata_matches_registry() -> None:
    manifest = json.loads((Path(__file__).parents[1] / "server.json").read_text())
    async with Client(create_app()) as client:
        result = client.initialize_result
        assert result is not None
        assert result.serverInfo.name == manifest["title"]
        assert result.serverInfo.version == manifest["version"]
        assert result.serverInfo.websiteUrl == manifest["websiteUrl"]
        instructions = result.instructions or ""
        assert manifest["description"] in instructions
        for text in (
            "unraid(action='help')",
            "action and subaction",
            "elicitation",
            "user approval",
        ):
            assert text in instructions

        tools = await client.list_tools()
        assert [tool.name for tool in tools] == ["unraid"]
