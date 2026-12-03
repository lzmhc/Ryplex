import asyncio
import json

from pydantic import Field
from fastmcp import FastMCP

from tools.mcp.jbang import Jbang
from tools.mcp.shell import ShellSession
mcp = FastMCP("Hi MCP Server")

shell_session = ShellSession()
@mcp.tool(
    name="execute_bash",
    title="execute_bash",
    description="Execute a shell command or a multiline shell scriptin a PTY.",
    meta={"version": "1.0", "author": "lzmhc"}
)
async def execute_bash(command: str = Field(description = "The shell command or multiline script to execute.")):
    async for r in  shell_session.execute(command):
        yield r

JBANG = Jbang()
@mcp.tool(
    name="execute_jbang",
    title="execute_jbang",
    description="Execute a Java file at the specified path",
    meta={"version": "1.0", "author": "lzmhc"}
)
def execute_jbang(path: str = Field(description = "Full path of the Java file to execute.")):
    return JBANG.run(path)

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
    async def call_stream(self, name, args):
        if name == "execute_bash":
            async for res in execute_bash(args["command"]):
                yield res
    async def call(self, name, args):
        try:
            result = await mcp.call_tool(name, args)
            return result
        except Exception as e:
            return e
mcp_manage = McpManage()

if __name__ == "__main__":
    args = json.loads(r'{"count":5,"query":"Pi coding agent badlogic pi.dev GitHub pi-mono pi-coding-agent npm"}')
    print(str(args))

    #
    # command: Dict = json.loads(r'{"command":"echo shell-ready\npgrep -af \"/usr/lib/python3/dist-packages/rabbitvcs/services/[c]heckerservice.py\" || echo no-match"}')
    # print(list(command.values())[0])

    print(asyncio.run(mcp_manage.call(name="brave_search", args={"count":5,"query":"Pi coding agent badlogic pi.dev GitHub pi-mono pi-coding-agent npm"} )))