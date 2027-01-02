"""Exercise structured output through a real in-process MCP client."""

import json

import jsonschema
import pytest
from fastmcp import Client, FastMCP

from unraid_mcp.core.response_limit import StructuredResponseLimitingMiddleware
from unraid_mcp.tools.unraid import _OPERATION_REGISTRY, register_unraid_tool


@pytest.mark.asyncio
@pytest.mark.parametrize("limit", [40000, 90])
async def test_help_envelope_and_truncation(limit: int) -> None:
    app = FastMCP("fixture", middleware=[StructuredResponseLimitingMiddleware(max_size=limit)])
    register_unraid_tool(app)
    async with Client(app) as client:
        schema = (await client.list_tools())[0].outputSchema
        assert schema is not None
        assert (
            len(schema["oneOf"])
            == sum(max(1, len(values)) for values in _OPERATION_REGISTRY.values()) + 1
        )
        result = await client.call_tool("unraid", {"action": "help"})
        assert not result.is_error
        assert result.structured_content is not None
        jsonschema.validate(result.structured_content, schema)
        assert result.structured_content["action"] == "help"
        if limit == 90:
            assert result.structured_content["truncated"]
            assert result.structured_content["result"] == json.loads(result.content[0].text)
        else:
            assert not result.structured_content["truncated"]
            assert result.structured_content["result"] == result.content[0].text
