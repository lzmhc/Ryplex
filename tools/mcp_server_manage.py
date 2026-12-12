import asyncio
import json
from contextlib import asynccontextmanager
from pathlib import Path
from fastmcp import ClientGroup

class McpServerManage():
    @asynccontextmanager
    async def connected(self):
        group: ClientGroup = ClientGroup.from_config(self.mcp_config)
        async with group:
            self.client_group: ClientGroup = group
            try:
                yield self
            finally:
                self.client_group = None
    def __init__(self):
        self.client_group = None
        self.mcp_config_path = Path(__file__).resolve().parent.parent / "config" / "mcp.json"
        self.mcp_config = None
        with open(self.mcp_config_path, "r") as f:
            self.mcp_config = json.load(f)
    async def generate_json(self):
        list_tools = await self.client_group.list_tools()
        tool_json = []
        for tool in list_tools:
            type = "function"
            name = tool.name
            description = tool.description
            parameters = tool.input_schema
            tool_json.append(
                {
                    "type": type,
                    "name": name,
                    "description": description,
                    "parameters": parameters,
                }
            )
        return tool_json

    async def call(self, name: str, args):
        result = await self.client_group.call_tool(name, args)
        return result.content
    # async def call_stream(self, name, args):
    #     tools: FunctionTool = await tmux_mcp.get_tool(name)
    #     func: Callable = tools.fn
    #     if name == "tmux_mcp_write":
    #         func(args)
    #     if name == "tmux_mcp_read":
    #         async for i in func():
    #             yield i
    #     if name == "tmux_mcp_kill":
    #         func()

mcp_server_manage = McpServerManage()

async def main():
    async with mcp_server_manage.connected():
        await mcp_server_manage.generate_json()
        # await mcp_server_manage.call("tmux_mcp_write", "echo \"第四次 MCP 测试！时间: $(date)\" && python3 --version")
        # print(await mcp_server_manage.call("shell_mcp_bash", {"command": "echo \"第四次 MCP 测试！时间: $(date)\" && python3 --version"}))
        # await mcp_server_manage.call("tmux_mcp_write", {"command": "echo \"第四次 MCP 测试！时间: $(date)\" && python3 --version"})

    # async with mcp_server_manage.connected():
    #     async for i in mcp_server_manage.call_stream("write", "echo \"第四次 MCP 测试！时间: $(date)\" && python3 --version"):
    #         print(i)
    #     async for i in mcp_server_manage.call_stream("kill", None):
    #         print(i)
        # async for i in mcp_server_manage.call_stream("read", None):
        #     print(i)
        # async for i in mcp_server_manage.call_stream("kill", None):
        #     print(i)
        # # print(await mcp_server_manage.call("tmux_mcp_read", {}))

if __name__ == "__main__":
    asyncio.run(main())
