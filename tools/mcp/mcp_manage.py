import asyncio

from pydantic import Field
from fastmcp import FastMCP

from tools.mcp.jbang import Jbang
from tools.mcp.shell import ShellSession
from tools.mcp.brave_search import brave_search
mcp = FastMCP("Hi MCP Server")

shell_session = ShellSession()
@mcp.tool(
    name="execute_bash",
    title="execute_bash",
    description="Execute a shell command or a multiline shell scriptin a PTY.",
    meta={"version": "1.0", "author": "lzmhc"}
)
def execute_bash(command: str = Field(description = "The shell command or multiline script to execute.")):
    return shell_session.execute(command)

JBANG = Jbang()
@mcp.tool(
    name="execute_jbang",
    title="execute_jbang",
    description="Execute a Java file at the specified path",
    meta={"version": "1.0", "author": "lzmhc"}
)
def execute_jbang(path: str = Field(description = "Full path of the Java file to execute.")):
    return JBANG.run(path)


@mcp.tool(
    name="brave_search",
    title="brave_search",
    description="联网搜索互联网最新信息",
    meta={"version": "1.0", "author": "lzmhc"}
)
def search(
        query: str = Field(description="搜索关键词"),
        count: int = Field(default=5, description="返回结果数量，默认5")):
    return brave_search(query, count)

class McpManage():
    def __init__(self):
        self.mcp = mcp
    async def get_mcp_tool(self):
        try:
            result = await self.mcp.list_tools()
            tool_dicts = [tool.model_dump() for tool in result]
            return tool_dicts
        except Exception as e:
            return []
    async def call(self, name, args):
        try:
            result = await mcp.call_tool(name, args)
            return result
        except Exception as e:
            return e
mcp_manage = McpManage()

if __name__ == "__main__":
    print(asyncio.run(mcp_manage.call(name="brave_search", args={"count":5,"query":"Pi coding agent badlogic pi.dev GitHub pi-mono pi-coding-agent npm"} )))