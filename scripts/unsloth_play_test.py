"""End-to-end test: ask the model loaded in Unsloth Studio to play a game through the graj MCP.

Usage: UNSLOTH_API_KEY=sk-unsloth-... python3 scripts/unsloth_play_test.py [prompt]
Streams the chat, prints tool calls/results briefly, saves the transcript to /tmp/graj-test.log.
"""
import json, os, sys, time, urllib.request

BASE = os.environ.get("UNSLOTH_URL", "http://127.0.0.1:8888")
KEY = os.environ["UNSLOTH_API_KEY"]
prompt = sys.argv[1] if len(sys.argv) > 1 else (
    "@graj-gry-turowe Zagraj w kółko i krzyżyk (tic tac toe) na poki.com przeciwko botowi i wygraj. "
    "Graj sam aż do końca partii, potem powiedz kto wygrał.")

models = json.load(urllib.request.urlopen(urllib.request.Request(
    BASE + "/v1/models", headers={"Authorization": "Bearer " + KEY})))
model = next((m["id"] for m in models["data"] if m.get("loaded")), None)
print("model:", model, flush=True)
body = {
    "model": model, "stream": True, "messages": [{"role": "user", "content": prompt}],
    "enable_tools": True, "enabled_tools": [], "mcp_enabled": True, "permission_mode": "off",
    "max_tool_calls_per_message": 60, "temperature": 0.3,
}
req = urllib.request.Request(BASE + "/v1/chat/completions", json.dumps(body).encode(),
                             {"Authorization": "Bearer " + KEY, "Content-Type": "application/json"})
log = open("/tmp/graj-test.log", "w")
t0 = time.time()
text = ""
with urllib.request.urlopen(req, timeout=3600) as r:
    for raw in r:
        line = raw.decode("utf-8", "replace").strip()
        log.write(line[:4000] + "\n"); log.flush()
        if not line.startswith("data:") or line == "data: [DONE]":
            continue
        try:
            ev = json.loads(line[5:])
        except Exception:
            continue
        typ = ev.get("type") or ev.get("object")
        if ev.get("type") in ("tool_start", "tool_call", "tool_end", "tool_result", "status"):
            s = json.dumps(ev, ensure_ascii=False)
            print(f"[{time.time()-t0:5.0f}s] {s[:300]}", flush=True)
            continue
        for ch in ev.get("choices", []):
            d = ch.get("delta", {})
            if d.get("content"):
                text += d["content"]
            for tc in d.get("tool_calls") or []:
                f = tc.get("function", {})
                if f.get("name"):
                    print(f"[{time.time()-t0:5.0f}s] CALL {f.get('name')} {f.get('arguments','')[:120]}", flush=True)
print("\n=== final text ===\n" + text[-3000:])
print(f"time {time.time()-t0:.0f}s")
