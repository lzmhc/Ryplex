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
        self.mcp_map: dict = {}
        with open(self.mcp_config_path, "r") as f:
            self.mcp_config = json.load(f)
    @asynccontextmanager
    async def connected(self):
        group: ClientGroup = ClientGroup.from_config(self.mcp_config)
        async with group:
            tools = await group.list_tools()
            self.client_group = group
            self.mcp_map = {tool.name: tool for tool in tools}
            try:
                yield self
            finally:
                self.client_group = None
                self.mcp_map.clear()
    def get_mcp_servers(self) -> dict:
        return self.mcp_map
    async def call_stream(self, name: str, args):
        result = await self.client_group.call_tool(name, args)
        for block in result.content:
            yield block.text
        # async for i in self.client_group.call_tool(name, arguments=args):
        #     print(i)
        #     yield i
    async def call(self, key, name, args):
        try:
            mcp_server = self.mcp_map[key]
            result = await mcp_server.call_tool(name, args)
            return result
        except Exception as e:
            return e
mcp_server_manage = McpServerManage()

if __name__ == "__main__":
    pass
    # print(mcp_server_manage.get_mcp_servers())
    # asyncio.run(mcp_server_manage.main())