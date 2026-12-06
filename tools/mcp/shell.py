import os
import pty
import select
import subprocess
import termios
from fastmcp import FastMCP
from pydantic import Field
mcp = FastMCP("shell_mcp")
class ShellSession:
    def __init__(self):
        self.master, slave = pty.openpty()
        env = os.environ.copy()
        env["TERM"] = "dumb"
        env["PS1"] = ""
        env["PROMPT_COMMAND"] = ""
        attr = termios.tcgetattr(slave)
        attr[1] &= ~termios.ONLCR
        attr[3] &= ~termios.ECHO
        termios.tcsetattr(slave, termios.TCSANOW, attr)
        self.proc = subprocess.Popen(
            ["/bin/bash", "--norc", "+m"],
            stdin=slave,
            stdout=slave,
            stderr=slave,
            close_fds=True,
            preexec_fn=os.setsid,
            env=env,
        )
        os.close(slave)
    async def execute(self, command: str):
        send = (command + "\n").encode("utf-8")
        os.write(self.master, send)
        while True:
            r, _, _ = select.select([self.master], [], [], 10)
            if not r:
                break
            chunk = os.read(self.master, 1024 * 20)
            if not chunk:
                break
            yield chunk.decode("utf-8")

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

if __name__ == "__main__":
    mcp.run()