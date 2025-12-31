# rmcp — Rust MCP Server (preview)

**rmcp** 是一个用 Rust 实现的最小 MCP（Model Context Protocol）服务器。


## 快速开始 ✅

### 先决条件
- Rust toolchain（stable; 包含 `cargo`）
- 网络访问（用于调用 Azure DevOps API 时）

### 构建
```bash
# 在项目根目录下
cargo build --release
```

### 运行（常见用法）
- 启动一个基于 stdio 的 MCP Server（用于与 MCP 客户端通过 stdin/stdout 交互）：

```bash
cargo run -- serve <organization>
# 例如:
cargo run -- serve test-org
```

- 以 CLI 方式调用已实现的工具（调用会使用环境变量 `ADO_MCP_AUTH_TOKEN` 作为默认 PAT）

```bash
# 列出项目
cargo run -- repositories list my-org

# 获取单个项目
cargo run -- repositories get my-org <project-id>

# 列出 pipeline 构建
cargo run -- pipelines list my-org

# 触发一个定义 id 的构建
cargo run -- pipelines queue my-org <definition-id>

# 查询 work-items (WIQL)，并获取完整 work-items
cargo run -- work-items wiql my-org "SELECT [System.Id] FROM WorkItems WHERE [System.WorkItemType] = 'Bug'" --fetch
```

### 认证
支持以下方式（按优先级或通过 `auth` 子命令选择）：
- 环境变量 PAT（默认变量名 `ADO_MCP_AUTH_TOKEN`）
  - 例如：
  ```bash
  export ADO_MCP_AUTH_TOKEN="<your-personal-access-token>"
  ```
- az CLI（`auth azcli` 子命令用于调试/检查）

示例：用 envvar 检查 token
```bash
cargo run -- auth envvar --var ADO_MCP_AUTH_TOKEN
```


## JSON-RPC（MCP）通过 stdio 示例 💬
rmcp 使用 Content-Length 封帧的 JSON-RPC（类似 LSP/Language Server）。服务器日志和诊断信息写到 stderr，JSON-RPC 消息通过 stdout 交换。

示例：使用 Python 与进程交互（发送 `initialize`、`list_tools`、`shutdown`）

```python
import subprocess
import json

p = subprocess.Popen(["cargo", "run", "--", "serve", "test"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)

def send(method, id=1):
    body = json.dumps({"jsonrpc":"2.0","id":id,"method":method,"params":{}})
    msg = f"Content-Length: {len(body)}\r\n\r\n{body}"
    p.stdin.write(msg.encode())
    p.stdin.flush()

def recv():
    # read headers
    headers = b""
    while not headers.endswith(b"\r\n\r\n"):
        headers += p.stdout.read(1)
    for line in headers.decode().splitlines():
        if line.lower().startswith("content-length:"):
            n = int(line.split(":",1)[1].strip())
            break
    body = p.stdout.read(n)
    return json.loads(body)

send("initialize", 1)
print(recv())

send("list_tools", 2)
print(recv())

send("shutdown", 3)
print(recv())

p.wait()
```

> 注意：服务器在运行时会把普通日志写到 stderr，确保只从 stdout 解析 JSON-RPC 消息。


## 运行测试 & 集成测试 🧪
- 单元测试：
```bash
cargo test
```

- 进程级集成测试（会编译并启动 rmcp 可执行文件，通过 stdin/stdout 与其交互）：
```bash
cargo test --test integration_mcp_stdio
```


## 已实现的功能（当前）
- CLI 命令集：`repositories`, `pipelines`, `work-items`, `validate-name`, `auth`, `list-tools` 等
- 基于 stdio 的 JSON-RPC MCP 服务器：支持 `initialize`、`list_tools`、`shutdown` 等方法
- 基本认证支持：ENV PAT（`ADO_MCP_AUTH_TOKEN`）、az CLI 占位实现、缓存与链式认证
- 单元测试与进程级集成测试（使用 `mockito`、`assert_cmd`）均已覆盖


## 开发 & 贡献 🔧
欢迎提交 issue 或 PR。常见贡献步骤：

- Fork 仓库，创建 feature 分支
- 添加或更新测试
- 提交 PR，保持简短、清晰的变更描述