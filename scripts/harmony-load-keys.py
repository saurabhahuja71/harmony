#!/usr/bin/env python3
"""Discover LLM API keys from tools already on this machine and print shell exports.

Sources (first non-placeholder wins per env var):
  - existing process environment
  - ~/.local/share/opencode/auth.json  (openrouter, opencode-go)
  - ~/.bashrc / ~/.profile exports     (GEMINI, MISTRAL, …)
  - ~/.oci/oci-genai-iad.key           (OCI GenAI)
  - gh auth token / ~/.config/gh/hosts.yml  (GITHUB_TOKEN)
  - ~/.cline/data/secrets.json         (only classic sk-/xai-/… keys if present)
  - ~/.continue/config.yaml            (apiKey fields)
  - ~/.hermes/.env, ~/.vibe/.env, ~/.fcc/.env
  - ~/.grok/auth.json                  (only if key looks like xai-… API key)

Cursor / Cline / Grok browser OAuth sessions are product logins, not portable
OpenAI-compatible API keys — those are skipped with a stderr note.

Usage:
  eval "$(python3 scripts/harmony-load-keys.py)"
"""

from __future__ import print_function

import json
import os
import re
import shlex
import sys
from pathlib import Path

PLACEHOLDERS = {
    "",
    "ollama",
    "sglang",
    "changeme",
    "none",
    "null",
    "your-key-here",
    "sk-...",
}

# env var -> list of loader callables returning Optional[str]
FOUND_SOURCES = {}  # env -> source label


def eprint(*args):
    print(*args, file=sys.stderr)


def is_real(value):
    if value is None:
        return False
    v = value.strip()
    if v.lower() in PLACEHOLDERS:
        return False
    # local stub paths / nonsense
    if v in {"/exit", "sglang", "ollama"}:
        return False
    return len(v) >= 8


def set_key(env_name, value, source):
    if not is_real(value):
        return False
    if env_name in FOUND_SOURCES:
        return False
    FOUND_SOURCES[env_name] = source
    os.environ[env_name] = value.strip()
    return True


def load_existing_env():
    for name in (
        "OPENROUTER_API_KEY",
        "OR_API_KEY",
        "OPENCODE_API_KEY",
        "OPENCODE_GO_API_KEY",
        "GEMINI_API_KEY",
        "GOOGLE_API_KEY",
        "OPENAI_API_KEY",
        "ANTHROPIC_API_KEY",
        "XAI_API_KEY",
        "GROK_API_KEY",
        "DEEPSEEK_API_KEY",
        "HF_TOKEN",
        "HUGGING_FACE_HUB_TOKEN",
        "GROQ_API_KEY",
        "GITHUB_TOKEN",
        "GH_TOKEN",
        "MISTRAL_API_KEY",
        "OCI_GENAI_API_KEY",
    ):
        if is_real(os.environ.get(name)):
            FOUND_SOURCES.setdefault(name, "env")


def load_opencode_auth():
    path = Path.home() / ".local/share/opencode/auth.json"
    if not path.is_file():
        return
    try:
        data = json.loads(path.read_text())
    except Exception as exc:
        eprint("harmony-load-keys: opencode auth unreadable:", exc)
        return
    for provider, env_name in (
        ("openrouter", "OPENROUTER_API_KEY"),
        ("opencode-go", "OPENCODE_API_KEY"),
        ("anthropic", "ANTHROPIC_API_KEY"),
        ("openai", "OPENAI_API_KEY"),
        ("gemini", "GEMINI_API_KEY"),
        ("google", "GEMINI_API_KEY"),
        ("xai", "XAI_API_KEY"),
        ("groq", "GROQ_API_KEY"),
        ("deepseek", "DEEPSEEK_API_KEY"),
        ("huggingface", "HF_TOKEN"),
    ):
        entry = data.get(provider) or {}
        if isinstance(entry, dict):
            set_key(env_name, entry.get("key") or entry.get("apiKey") or "", "opencode:" + provider)


def load_bashrc_exports():
    for name in (".bashrc", ".profile", ".bash_profile", ".zshrc"):
        path = Path.home() / name
        if not path.is_file():
            continue
        try:
            text = path.read_text(errors="ignore")
        except Exception:
            continue
        for m in re.finditer(
            r"^(?:export\s+)?([A-Z][A-Z0-9_]*(?:API_KEY|TOKEN|_TOKEN))\s*=\s*(?:\"([^\"]*)\"|'([^']*)'|(\S+))",
            text,
            re.M,
        ):
            env = m.group(1)
            val = m.group(2) or m.group(3) or m.group(4) or ""
            if env in {
                "OPENROUTER_API_KEY",
                "GEMINI_API_KEY",
                "GOOGLE_API_KEY",
                "OPENAI_API_KEY",
                "ANTHROPIC_API_KEY",
                "XAI_API_KEY",
                "DEEPSEEK_API_KEY",
                "HF_TOKEN",
                "GROQ_API_KEY",
                "MISTRAL_API_KEY",
                "GITHUB_TOKEN",
                "GH_TOKEN",
                "OCI_GENAI_API_KEY",
            }:
                set_key(env, val, path.name)


def load_oci_keyfile():
    path = Path(
        os.environ.get("OCI_GENAI_KEY_FILE")
        or (Path.home() / ".oci/oci-genai-iad.key")
    )
    if path.is_file():
        set_key("OCI_GENAI_API_KEY", path.read_text().strip(), str(path))


def load_github_token():
    # Prefer gh CLI
    try:
        import subprocess

        out = subprocess.check_output(
            ["gh", "auth", "token"], stderr=subprocess.DEVNULL, universal_newlines=True
        ).strip()
        if set_key("GITHUB_TOKEN", out, "gh auth token"):
            return
    except Exception:
        pass
    hosts = Path.home() / ".config/gh/hosts.yml"
    if hosts.is_file():
        text = hosts.read_text(errors="ignore")
        m = re.search(r"oauth_token:\s*(\S+)", text)
        if m:
            set_key("GITHUB_TOKEN", m.group(1), "gh hosts.yml")


def load_dotenv(path, label):
    path = Path(path)
    if not path.is_file():
        return
    try:
        text = path.read_text(errors="ignore")
    except Exception:
        return
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        k, v = line.split("=", 1)
        k = k.strip()
        v = v.strip().strip('"').strip("'")
        if k.endswith("API_KEY") or k.endswith("_TOKEN") or k in {"HF_TOKEN", "GITHUB_TOKEN"}:
            set_key(k, v, label)


def load_continue_yaml():
    path = Path.home() / ".continue/config.yaml"
    if not path.is_file():
        return
    text = path.read_text(errors="ignore")
    # Very small YAML scrape: apiKey: value under known providers is rare; also env-style
    for m in re.finditer(r"apiKey:\s*[\"']?([^\s\"']+)[\"']?", text):
        val = m.group(1)
        if not is_real(val):
            continue
        # Heuristic route by prefix
        if val.startswith("sk-or-"):
            set_key("OPENROUTER_API_KEY", val, "continue")
        elif val.startswith("sk-ant-"):
            set_key("ANTHROPIC_API_KEY", val, "continue")
        elif val.startswith("xai-"):
            set_key("XAI_API_KEY", val, "continue")
        elif val.startswith("AIza") or val.startswith("AQ."):
            set_key("GEMINI_API_KEY", val, "continue")
        elif val.startswith("gsk_"):
            set_key("GROQ_API_KEY", val, "continue")
        elif val.startswith("hf_"):
            set_key("HF_TOKEN", val, "continue")
        elif val.startswith("sk-"):
            set_key("OPENAI_API_KEY", val, "continue")


def load_cline_secrets():
    path = Path.home() / ".cline/data/secrets.json"
    if not path.is_file():
        return
    try:
        data = json.loads(path.read_text())
    except Exception:
        return
    # Map known cline secret field names if they ever hold classic API keys
    mapping = {
        "openRouterApiKey": "OPENROUTER_API_KEY",
        "openrouterApiKey": "OPENROUTER_API_KEY",
        "anthropicApiKey": "ANTHROPIC_API_KEY",
        "openaiApiKey": "OPENAI_API_KEY",
        "openAiNativeApiKey": "OPENAI_API_KEY",
        "geminiApiKey": "GEMINI_API_KEY",
        "deepSeekApiKey": "DEEPSEEK_API_KEY",
        "qwenApiKey": "OPENAI_API_KEY",
        "xaiApiKey": "XAI_API_KEY",
        "groqApiKey": "GROQ_API_KEY",
        "huggingfaceApiKey": "HF_TOKEN",
        "mistralApiKey": "MISTRAL_API_KEY",
    }
    for field, env in mapping.items():
        val = data.get(field)
        if isinstance(val, str):
            set_key(env, val, "cline:" + field)
    # Also scan string values for classic key prefixes
    for field, val in data.items():
        if not isinstance(val, str):
            continue
        if val.startswith("sk-or-"):
            set_key("OPENROUTER_API_KEY", val, "cline:" + field)
        elif val.startswith("sk-ant-"):
            set_key("ANTHROPIC_API_KEY", val, "cline:" + field)
        elif val.startswith("xai-"):
            set_key("XAI_API_KEY", val, "cline:" + field)
        elif val.startswith("AIza") or val.startswith("AQ."):
            set_key("GEMINI_API_KEY", val, "cline:" + field)


def load_grok_auth():
    """Only accept real xAI API keys (xai-…). OIDC JWTs are Grok-CLI login tokens."""
    path = Path.home() / ".grok/auth.json"
    if not path.is_file():
        return
    try:
        data = json.loads(path.read_text())
    except Exception:
        return
    oidc_seen = False
    for _k, entry in data.items():
        if not isinstance(entry, dict):
            continue
        key = entry.get("key") or entry.get("api_key") or ""
        if isinstance(key, str) and key.startswith("xai-"):
            set_key("XAI_API_KEY", key, "grok auth.json")
        elif isinstance(key, str) and key.startswith("eyJ"):
            oidc_seen = True
    if oidc_seen and "XAI_API_KEY" not in FOUND_SOURCES:
        eprint(
            "harmony-load-keys: Grok CLI is logged in via OIDC (not an xai- API key); "
            "use OCI GenAI for Grok, or export XAI_API_KEY from console.x.ai"
        )


def load_cursor_note():
    # Cursor stores product OAuth in cli-config authInfo — not a provider API key.
    path = Path.home() / ".cursor/cli-config.json"
    if path.is_file():
        eprint(
            "harmony-load-keys: Cursor login found (subscription OAuth) — "
            "no portable provider API key to import"
        )


def normalize_aliases():
    """Copy alias env vars into the canonical names Harmony configs expect."""
    aliases = [
        ("OR_API_KEY", "OPENROUTER_API_KEY"),
        ("OPENCODE_GO_API_KEY", "OPENCODE_API_KEY"),
        ("GOOGLE_API_KEY", "GEMINI_API_KEY"),
        ("GROK_API_KEY", "XAI_API_KEY"),
        ("HUGGING_FACE_HUB_TOKEN", "HF_TOKEN"),
        ("GH_TOKEN", "GITHUB_TOKEN"),
    ]
    for src, dst in aliases:
        if dst not in FOUND_SOURCES and is_real(os.environ.get(src)):
            set_key(dst, os.environ.get(src), "alias:" + src)


def main():
    load_existing_env()
    load_opencode_auth()
    load_bashrc_exports()
    load_oci_keyfile()
    load_github_token()
    load_dotenv(Path.home() / ".hermes/.env", "hermes.env")
    load_dotenv(Path.home() / ".vibe/.env", "vibe.env")
    load_dotenv(Path.home() / ".fcc/.env", "fcc.env")
    load_continue_yaml()
    load_cline_secrets()
    load_grok_auth()
    load_cursor_note()
    normalize_aliases()

    # Emit exports for canonical keys Harmony cares about
    emit = [
        "OPENROUTER_API_KEY",
        "OPENCODE_API_KEY",
        "GEMINI_API_KEY",
        "OPENAI_API_KEY",
        "ANTHROPIC_API_KEY",
        "XAI_API_KEY",
        "DEEPSEEK_API_KEY",
        "HF_TOKEN",
        "GROQ_API_KEY",
        "GITHUB_TOKEN",
        "MISTRAL_API_KEY",
        "OCI_GENAI_API_KEY",
    ]
    loaded = []
    for name in emit:
        val = os.environ.get(name)
        if name in FOUND_SOURCES and is_real(val):
            print("export {}={}".format(name, shlex.quote(val)))
            loaded.append("{} ({})".format(name, FOUND_SOURCES[name]))
    if loaded:
        eprint("harmony-load-keys: loaded " + ", ".join(loaded))
    else:
        eprint("harmony-load-keys: no cloud API keys discovered")


if __name__ == "__main__":
    main()
