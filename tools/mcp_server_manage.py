import asyncio
import json
from contextlib import asynccontextmanager
from pathlib import Path

from fastmcp import ClientGroup
from fastmcp.tools import FunctionTool
from mcp_types import Tool


class McpServerManage():
    def __init__(self):
        self.client_group = None
        self.mcp_config_path = Path(__file__).resolve().parent.parent / "config" / "mcp.json"
        self.mcp_config = None
        with open(self.mcp_config_path, "r") as f:
            self.mcp_config = json.load(f)
    @asynccontextmanager
    async def connected(self):
        group: ClientGroup = ClientGroup.from_config(self.mcp_config)
        async with group:
            self.client_group = group
            try:
                yield self
            finally:
                self.client_group = None

    async def call(self, name: str, args):
        result = await self.client_group.call_tool(name, args)
        for block in result.content:
            yield block.text

mcp_server_manage = McpServerManage()

if __name__ == "__main__":
    pass
    # print(mcp_server_manage.get_mcp_servers())
    # asyncio.run(mcp_server_manage.main())