"""xai-mac-only: the only Python module that names the xAI endpoint or reads the xAI key.

Policy: the xAI API is never called on Linux. Live calls exist only on macOS
(sys.platform == "darwin"), with the owner's own key. On every other OS
``read_key()`` returns "" (so callers run dry) and ``chat_url()`` raises.
See docs/ARCHITECTURE_MODES.md ("xAI is macOS-only").
"""

from __future__ import annotations

import os
import sys

LIVE_ALLOWED = sys.platform == "darwin"
_KEY_VARS = ("XAI_API_KEY", "xai_api_key")


def read_key() -> str:
    """The owner's key on macOS; always "" elsewhere (no key is read on Linux)."""
    if sys.platform != "darwin":
        return ""
    for k in _KEY_VARS:
        v = (os.environ.get(k) or "").strip()
        if v:
            return v
    return ""


def chat_url() -> str:
    if sys.platform != "darwin":
        raise RuntimeError("live xAI calls are macOS-only; this OS runs dry (Mode 3 is structure only on Linux)")
    return "https://api.x.ai/v1/chat/completions"
