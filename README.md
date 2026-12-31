# harmony

**harmony** is a local-first, production-oriented terminal coding agent written in Rust.
It combines a streaming LLM agent loop, safe file/shell tools, GitLab helpers, parallel
sub-agents, SSH remote execution, MCP tools, and a ratatui TUI — all driven by TOML
configuration.

Current release: **v1.1.39** · [GitHub Releases](https://github.com/saurabhahuja71/harmony/releases)

## Architecture

```mermaid
flowchart TB
    subgraph CLI["harmony CLI"]
        TUI[TUI - ratatui]
        Exec[Headless exec]
        Parallel[Parallel runner]
    end

    subgraph Core["harmony-core"]
        Agent[Agent Loop]
        Session[Session Store]
        Summarize[Context Summarizer]
    end

    subgraph Providers["harmony-provider"]
        Router[Provider Router]
        OpenAI[OpenAI-compatible]
        Ollama[Ollama]
    end

    subgraph Tools["harmony-tool + harmony-mcp + harmony-ssh"]
        File[read/write/edit/list]
        Shell[Shell executor]
        Search[grep/glob]
        Git[git status/diff]
        GitLab[GitLab CI/MR tools]
        MCP[MCP tools]
        SSH[remote_exec / ssh_execute]
    end

    subgraph Safety["harmony-safety"]
        Sandbox[Path + command sandbox]
        Trust[Workspace trust]
        Audit[Audit log]
    end

    TUI --> Agent
    Exec --> Agent
    Parallel --> Agent
    Agent --> Router
    Router --> OpenAI
    Router --> Ollama
    Agent --> Tools
    Tools --> Sandbox
    Tools --> Audit
    Agent --> Session
    Agent --> Summarize
```

### Crate layout

| Crate | Responsibility |
|-------|----------------|
| `harmony` | CLI entrypoint (`harmony`, `harmony exec`, `upgrade`, …) |
| `harmony-config` | TOML configuration loading/saving |
| `harmony-core` | Agent loop, sessions, context management, goals |
| `harmony-provider` | LLM providers + failover router |
| `harmony-tool` | Tool registry (files, shell, git, GitLab, HTTP, …) |
| `harmony-mcp` | MCP client — tools registered as `mcp_<server>_<tool>` |
| `harmony-safety` | Sandbox, workspace trust, audit logging |
| `harmony-parallel` | Parallel sub-agent execution (git worktrees) |
| `harmony-ssh` | SSH host management and remote tools |
| `harmony-tui` | Interactive terminal UI + slash commands |

### Agent loop

1. User message appended to session
2. Context summarized if over threshold
3. LLM called with tool definitions (streaming)
4. Tool calls executed concurrently per turn
5. Results fed back until no more tool calls or max turns
6. Session auto-saved under `~/.harmony/sessions/` (override with `HARMONY_SESSION_DIR`)

## Installation

### Prebuilt binary (Linux x86_64) — recommended

Assets on every release:

| Asset | Purpose |
|-------|---------|
| `harmony-linux-x86_64` | Raw binary (stable name; use with `…/latest/download/…`) |
| `harmony-<version>-linux-x86_64.tar.gz` | Tarball containing that binary + `SHA256SUMS` |
| `SHA256SUMS` | Standalone checksum file (required by `harmony upgrade`) |

There is **no** asset named bare `harmony` — that URL returns 404. `harmony upgrade`
downloads `harmony-linux-x86_64` and verifies it against the `SHA256SUMS` asset.

```bash
# Binary (stable asset name on every release)
curl -fsSL -o harmony \
  https://github.com/saurabhahuja71/harmony/releases/latest/download/harmony-linux-x86_64
chmod +x harmony
mkdir -p ~/.local/bin
mv harmony ~/.local/bin/harmony
# ensure ~/.local/bin is on PATH

harmony --version   # e.g. harmony 1.1.39

# Or versioned tarball
VERSION=1.1.39
curl -fsSL -O \
  "https://github.com/saurabhahuja71/harmony/releases/download/v${VERSION}/harmony-${VERSION}-linux-x86_64.tar.gz"
tar xzf "harmony-${VERSION}-linux-x86_64.tar.gz"
install -m 755 harmony-linux-x86_64 ~/.local/bin/harmony

# Later upgrades (after 1.1.39+ is installed):
harmony upgrade
```


Behind an HTTP(S) proxy, keep `https_proxy` / `HTTPS_PROXY` set (curl uses them).
GitHub release downloads redirect to `release-assets.githubusercontent.com`; if that
host is blocked, download elsewhere and copy the binary in.

**Runtime:** Linux x86_64 (glibc). Optional: `git` (worktrees / git tools), `ssh` (remote tools).

### Build from source

**Requirements:** recent stable Rust (edition 2021), `bash`, optional `git` / `ssh`

```bash
git clone https://github.com/saurabhahuja71/harmony.git
cd harmony
cargo build --release -p harmony --bin harmony
install -m 755 target/release/harmony ~/.local/bin/harmony
harmony --version
```

If you set `CARGO_TARGET_DIR`, the binary is `$CARGO_TARGET_DIR/release/harmony`.

Create a default config with:

```bash
harmony init    # writes ~/.harmony/config.toml when missing
```

See [`config.example.toml`](config.example.toml) for options. Multi-cloud presets live in
[`config.multi.toml`](config.multi.toml). Local stacks (Ollama / SGLang) are below and in
the example file.

## Quick start

```bash
# Trust workspace and start interactive TUI (default command)
harmony --trust

# Headless single task
harmony exec "list all Rust files and summarize the project structure"

# Override model
harmony --model gpt-4o --trust

# Resume a session
harmony chat --session <session-id>
# or inside the TUI: /resume
```

### Provider setup

Harmony talks to **any OpenAI-compatible Chat Completions API**, plus a first-class
**Ollama** provider. Enabled providers whose credentials are ready (API key present, or
Ollama with no key) are tried in `priority` order (lower = first) with automatic failover.

Point `base_url` at your server; Harmony appends `/v1/chat/completions` unless the URL
already ends with `/v1` or `/chat/completions`.

#### Multi-provider presets (`config.multi.toml`) — recommended flexible setup

[`config.multi.toml`](config.multi.toml) keeps OCI GenAI, OpenRouter, OpenAI, xAI, Gemini,
DeepSeek, Hugging Face, Groq, GitHub Models, and Ollama in one file. Providers with
`api_key_env` are used only when that env var is set (missing keys do not break startup).

| Provider | Env key | Typical models |
|----------|---------|----------------|
| `oci-genai` | `OCI_GENAI_API_KEY` (+ `OCI_GENAI_PROJECT_ID` header) | Sol / Terra / Luna / Grok |
| `openrouter` | `OPENROUTER_API_KEY` | Claude, Gemini, DeepSeek, … |
| `openai` | `OPENAI_API_KEY` | gpt-4.1, gpt-4o, … |
| `xai` | `XAI_API_KEY` | grok-3, … |
| `gemini` | `GEMINI_API_KEY` | gemini-2.5-pro, … |
| `deepseek` | `DEEPSEEK_API_KEY` | deepseek-chat, … |
| `huggingface` | `HF_TOKEN` | Llama / Qwen Instruct |
| `groq` | `GROQ_API_KEY` | llama-3.3-70b, … |
| `github-models` | `GITHUB_TOKEN` or `GH_TOKEN` | GitHub Models catalog |
| `ollama` | (none) | local models |

`oh` auto-imports keys it can find on this machine (OpenCode auth, Gemini/Mistral
from your shell, OCI key file, `gh auth token` for GitHub Models, plus classic keys
in Cline/Continue/.env files when present). Cursor and Grok *browser logins* are
product OAuth — they are not portable API keys; Grok still works through OCI GenAI.

In the TUI:

1. `/provider` — pick a provider (ready ones first; others show “need key”)
2. `/model` — pick a model from that provider’s list

Claude is available via OpenRouter (`OPENROUTER_API_KEY`) or any Anthropic-compatible
OpenAI-style proxy you add as another `[[providers]]` block.

```bash
harmony --config config.multi.toml --trust
# or export HARMONY_CONFIG=/path/to/config.multi.toml
```

#### Ollama (local)

```bash
ollama pull qwen2.5-coder:32b
```

```toml
[agent]
model = "qwen2.5-coder:32b"
temperature = 0.2
max_tokens = 4096
max_turns = 50

[[providers]]
name = "ollama"
kind = "ollama"
base_url = "http://127.0.0.1:11434"
models = ["qwen2.5-coder:32b", "llama3.2", "codellama"]
enabled = true
priority = 10
```

Tips: match `[agent].model` to `ollama list`; use a smaller context window in `[session]` for long runs.

#### SGLang (OpenAI-compatible)

```toml
[agent]
model = "qwen2.5-coder-32b-q4_k_m.gguf"

[[providers]]
name = "sglang"
kind = "openai_compatible"
base_url = "http://127.0.0.1:30000"
api_key = "sglang"
models = []          # empty = accept any model name
enabled = true
priority = 1
```

#### OpenAI / Groq / other OpenAI-compatible APIs

```toml
[[providers]]
name = "openai"
kind = "openai_compatible"
base_url = "https://api.openai.com"   # or …/v1 — both work
api_key_env = "OPENAI_API_KEY"
models = ["gpt-4o"]
enabled = true
priority = 5

[agent]
model = "gpt-4o"
```

#### OCI Generative AI

Presets: [`config.oci-sol.toml`](config.oci-sol.toml), [`config.oci-grok.toml`](config.oci-grok.toml),
or the `oci-genai` block in `config.multi.toml`.

```bash
export OCI_GENAI_API_KEY="$(<"$HOME/.oci/oci-genai-iad.key")"
export OCI_GENAI_PROJECT_ID="your-generative-ai-project-ocid"
harmony --config config.oci-sol.toml --trust
```

The preset sends OCI’s required `OpenAI-Project` header. A local `oh` shell helper can
load the same env and default to `config.multi.toml` without storing credentials in the repo.

## Slash commands (TUI)

| Command | Description |
|---------|-------------|
| `/help` | Show slash-command help |
| `/provider [name]` | Choose LLM provider (picker, or jump by name). Alias: `/providers` |
| `/model [name]` | Open model picker, or set model by name |
| `/mode ask\|allow\|plan` | Permission mode (`Shift+Tab` cycles) |
| `/tools` | List available tools |
| `/clear` | Clear the output pane |
| `/new` | Start a fresh session |
| `/compact` | Summarize / drop older messages when the session is long |
| `/todo` | Toggle todo panel (`/todo add <task>`, `/todo clear`). Alias: `/todos` |
| `/resume` | Resume the last session |
| `/skills` | List loaded skills |
| `/goal` | Show long-running poll/fix goal status. Alias: `/poll` |
| `/stop` | Cancel an active long-running poll/fix loop |
| `/ssh list` | List SSH hosts |
| `/ssh connect <alias>` | Connect to host |
| `/ssh exec <alias> <cmd>` | Run remote command |
| `/parallel task1; task2` | Queue parallel tasks |
| `/debug` | Toggle debug mode info |
| `/mouse` | Toggle mouse capture + text selection (`F6` / `F8`). Alias: `/toggle-mouse` |
| `/workspace` | Toggle workspace path restriction. Alias: `/toggle-workspace` |
| `/quit` / `/exit` | Exit (aborts in-flight turn and saves) |

## TUI features

Layout (top → bottom): **workspace path** · **Output** · **Activity** · **Harmony** bar · **Input** · **shortcuts**.

- **Workspace path bar:** full path on top; drag to select and copy (`Ctrl+C` / `Ctrl+Shift+C`).
- **Activity row:** live `thinking` / `executing` / idle status above the Harmony identity bar.
- **Streaming transcript:** word-wrap, scrollbar, mouse wheel, `PageUp`/`PageDown`, click tool headers to expand/collapse (long outputs auto-fold).
- **Provider / model pickers:** `/provider` and `/model` with ↑/↓ + Enter; providers without keys show “need key”.
- **Options picker:** `ask_options` shows a numbered picker (↑/↓ + Enter, or click); typing switches to a custom answer; `Esc` dismisses. Options render inline with the Output panel.
- **Todo side panel:** hidden by default. `Ctrl+T` or `/todo` opens it; `Space` toggles, `d` deletes, `[`/`]` resize while focused.
- **Text selection & copy:** mouse drag; `Ctrl+X` cuts input selection; `Ctrl+V` pastes.
- **Multiline input:** `Shift+Enter` newline; `↑/↓` history; `Ctrl+A` select all in input.
- **Queue bump:** while a turn is busy, empty **Enter twice** aborts the current turn and runs the next queued prompt now.
- **Tool approvals:** default permission mode is `allow`. `/mode ask` prompts on destructive commands; `/mode plan` proposes changes before execution. `Shift+Tab` cycles modes.
- **Reasoning display:** providers that stream `reasoning_content` show a timed thought block (collapsed by default).
- **Shortcuts / status:** bottom row shows key hints; token count, context %, permission mode, and mouse state. Mouse starts **off**; enable with `F6`, `F8`, or `/mouse`. `Ctrl+Q` quits immediately; `Esc` / `Ctrl+C` stop the in-flight turn.

## CLI reference

```bash
harmony                              # Interactive TUI (same as `harmony chat`)
harmony chat --session <id>          # Resume session by ID
harmony exec "task"                  # Headless execution
harmony exec "task" --format json
harmony parallel --tasks "fix tests; update docs"
harmony sessions list
harmony sessions delete <id>
harmony ssh list
harmony ssh connect prod
harmony ssh exec prod "uptime"
harmony debug analyze error.log
harmony debug start -- ./myapp --arg
harmony debug start --debugger gdb -- ./myapp
harmony init                         # Create ~/.harmony/config.toml if missing
harmony upgrade                      # Download latest GitHub release over this binary
harmony eval --all --format json     # Autonomy contract evaluations
```

### Flags

| Flag | Description |
|------|-------------|
| `-c, --config <path>` | Config file path |
| `-w, --workspace <dir>` | Workspace root (default: `.`) |
| `-m, --model <name>` | Model override |
| `--trust` | Trust workspace without prompt |
| `--full-auto` | Skip destructive action confirmations |

## Tools

| Tool | Description |
|------|-------------|
| `read_file` | Read file with optional line offset/limit |
| `write_file` | Write/create files |
| `edit_file` | Surgical search-and-replace |
| `list_dir` | List directory (optional recursive) |
| `grep` | Regex search across files |
| `glob` | Find files by glob pattern |
| `project_index` | Build project structure + symbol index |
| `search_codebase` | Relevance search across indexed project |
| `code_outline` | Extract functions/structs/classes from source |
| `shell` | Execute sandboxed shell commands |
| `run_tests` | Focused test/build/typecheck/lint with bounded output |
| `analyze_failure` | Root-cause hint from logs / command output |
| `http_request` | Bounded GET/POST/PUT/PATCH/DELETE to explicit URLs |
| `git_status` / `git_diff` / `git_log` / `git_commit` | Git helpers |
| `todo` | Add/complete/reopen/remove tasks (live TUI todo list) |
| `ask_options` | Ask the user to pick from options (TUI picker) |
| `read_skill` | Load a skill workflow by name |
| `credential_status` | Check whether a GitLab token env var exists (no secret leak) |
| `gitlab_investigate_failed_jobs` | Investigate failed GitLab CI jobs/pipelines |
| `gitlab_retry_job` / `gitlab_retry_pipeline` | Retry GitLab job or pipeline |
| `gitlab_merge_request_status` | MR status for goal-oriented workflows |
| `remote_exec` / `remote_read_file` / `remote_list_dir` | SSH remote tools (when hosts configured) |
| `ssh_execute` | SSH execute helper registered with the same host list |
| `mcp_<server>_<tool>` | Tools from configured MCP servers |

Disable HTTP with `[tools].http = false`. GitLab tools use `GITLAB_TOKEN` / `GL_TOKEN`
(or values discovered from the environment) and never print secrets.

## MCP integration

Configure MCP servers in config. Tools are auto-registered as `mcp_<server>_<tool>`:

```toml
[[mcp.servers]]
name = "filesystem"
command = "npx"
args = ["-y", "@modelcontextprotocol/server-filesystem", "/path/to/workspace"]
```

## Safety model

- **Workspace trust:** untrusted workspaces are blocked until `--trust` or explicit trust
- **Path sandbox:** file operations restricted to workspace by default (`/workspace` toggles)
- **Command allow-list:** only approved commands run via the `shell` tool
- **Destructive confirmation:** `rm`, `git reset --hard`, etc. require confirmation unless `--full-auto`
- **Audit log:** tool calls logged to `~/.harmony/audit.log` (override with `HARMONY_AUDIT_LOG_PATH`)

## Parallel execution

```bash
harmony parallel --tasks "add unit tests for auth; document API endpoints; fix clippy warnings"
```

Each task runs in an isolated agent session concurrently. In git repos, tasks automatically
use **git worktrees** for safer parallel edits.

## SSH

```toml
[[ssh.hosts]]
alias = "prod"
host = "10.0.0.1"
port = 22
user = "deploy"
identity_file = "~/.ssh/id_ed25519"
```

```bash
harmony ssh connect prod
harmony ssh exec prod "journalctl -u myapp -n 50"
```

## Debugging

```bash
harmony debug analyze /var/log/app.log
harmony debug start -- ./target/debug/myapp
harmony debug start --debugger gdb -- ./myapp
```

## Goal-oriented autonomy

Harmony persists goal criteria and evidence with every session. For code changes it
expects inspection, an edit, diff review, and focused verification before reporting
completion. Repeated failed tool actions count as recovery attempts; after the bounded
retry threshold Harmony stops and asks for direction.

Long-running poll/fix goals (for example “keep fixing CI for 2 hours”) can be attached
from natural language. In the TUI:

- `/goal` or `/poll` — show status
- `/stop` — cancel the active poll/fix loop

```bash
harmony eval --all --format json
harmony upgrade
```

## Configuration

Examples in the repo:

| File | Use |
|------|-----|
| [`config.example.toml`](config.example.toml) | Annotated full example |
| [`config.multi.toml`](config.multi.toml) | Multi-cloud presets + `/provider` |
| [`config.oci-sol.toml`](config.oci-sol.toml) | OCI GenAI Sol default |
| [`config.oci-grok.toml`](config.oci-grok.toml) | OCI-hosted Grok |
| [`config.oci-qwen.toml`](config.oci-qwen.toml) | Mumbai llm (`10.2.1.221`) via `qwen-tunnel` / `oh-qwen` |
| [`config.ollama-daily.toml`](config.ollama-daily.toml) | Local Ollama daily driver |
| [`config.sglang.toml`](config.sglang.toml) / `config.sglang-hq.toml` | SGLang |

Key sections:

- `[agent]` — model, temperature, max tokens, system prompt, `permission_mode`, `full_auto`
- `[[providers]]` — LLM providers; ready credentials preferred by the router
- `[safety]` — sandbox rules, allow-list, audit settings
- `[tools]` — enable/disable tool groups (`http`, `shell`, `git`, …)
- `[session]` — persistence and context window settings
- `[[ssh.hosts]]` — remote machines
- `[[mcp.servers]]` — MCP server processes

Harmony stores config, sessions, skills, and logs under `~/.harmony/`. If no Harmony
config exists, it still reads a legacy `~/.forge/config.toml` when present.

## Extensibility

- **Skills/plugins:** `skills/` in the workspace or `~/.harmony/skills/` — each directory with a `SKILL.md`
- **MCP client:** `[[mcp.servers]]` — tools auto-registered as `mcp_<server>_<tool>`
- **Hooks:** pre/post tool and turn lifecycle via `HookRegistry` (see [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md))
- **Worktree isolation:** parallel agents in git worktrees (`harmony-parallel`)

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for implementation status and roadmap.

## Development

```bash
cargo build -p harmony --bin harmony
cargo test
RUST_LOG=harmony=debug harmony --trust exec "hello"
```

## License

MIT
