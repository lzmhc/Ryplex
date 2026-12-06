# Ryplex
Rust And Python Complex Agent.

![image](./tui/image-256x455.png)

## Screenshots

![](./Screenshots.png)


## Start

### 1. Install Dependencies

```bash
cd Ryplex
python3 -m venv .venv
source .venv/bin/activate
pip3 install fastapi uvicorn openai pyyaml requests fastmcp
```

### 2. Configuration

```bash
cp config/config.json.example config/config.json
```

### 3. Start Service

```bash
chmod +x start.sh
./start.sh
```

The service will start at `http://127.0.0.1:8000`.

### 4. Terminal Client

```bash
cd tui
cargo run
```

## MCP

1. shell
2. web search

## Support Agent Config

1. pi
2. codex

## Tech Stack

- **loop**: Python, FastAPI, FastMCP
- **tui**: Rust, Ratatui
