"""The server and its tool offer pictures that exist in the repository."""

from pathlib import Path

from unraid_mcp.server import create_app


ASSETS = Path(__file__).resolve().parents[2] / "assets"


async def test_server_and_tool_have_icons_with_files() -> None:
    app = create_app()
    tools = await app.list_tools()
    groups = [app.icons, *(tool.icons for tool in tools)]
    assert len(groups) > 1
    for icons in groups:
        assert icons
        for icon in icons:
            assert (ASSETS / str(icon.src).split("/main/assets/")[1]).is_file()
