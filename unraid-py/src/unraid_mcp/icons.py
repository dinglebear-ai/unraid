"""The pictures apps show for this server and its tool.

They are links to the files in ``assets/``, so a tool list stays small.
"""

from mcp.types import Icon


_ASSETS = "https://raw.githubusercontent.com/dinglebear-ai/unraid/main/assets"

SERVER_ICONS = [
    Icon(src=f"{_ASSETS}/brand/icon-512.png", mimeType="image/png", sizes=["512x512"]),
    Icon(src=f"{_ASSETS}/brand/icon.svg", mimeType="image/svg+xml", sizes=["any"]),
]

TOOL_ICONS = [Icon(src=f"{_ASSETS}/icons/server.png", mimeType="image/png", sizes=["64x64"])]
