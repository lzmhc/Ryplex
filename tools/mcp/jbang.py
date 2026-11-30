import subprocess
from pathlib import Path

class Jbang:
    def __init__(self):
        self.jbang_command = Path(__file__).resolve().parent / "jbang" / "bin" / "jbang"
    def run(self, java_file_path: str):
        p = subprocess.Popen(
            [self.jbang_command, java_file_path],
            stdout=subprocess.PIPE,
            text=True
        )
        for line in p.stdout:
            yield line
