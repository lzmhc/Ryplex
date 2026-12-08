import asyncio
import json
from contextlib import asynccontextmanager
from pathlib import Path

from fastmcp import ClientGroup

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
        return result.content

mcp_server_manage = McpServerManage()

async def main():
    async with mcp_server_manage.connected():
        print(await mcp_server_manage.call("shell_mcp_execute_bash", {"command": "echo \"第四次 MCP 测试！时间: $(date)\" && python3 --version"}))

if __name__ == "__main__":
    asyncio.run(main())
