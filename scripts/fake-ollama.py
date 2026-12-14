#!/usr/bin/env python3
"""A stand-in for Ollama, for clicking through the AI Overview without a model.

It answers the four calls Appmenu makes, on 127.0.0.1:11434 like the real one:

  /api/tags      the installed models (start with --models, grows after a pull)
  /api/pull      a streamed download with progress over two layers
  /api/chat      the trial answer ("OK") and AI Overview answers built from the
                 sources in the question: one backed statement per source, one
                 statement that its passage does not back, one invented passage
  /api/generate  unloading a model (keep_alive 0)

Nothing here is a real model: it only lets you see every state of the
interface (download with cancel, trial run, statements, dropped statements,
follow-up questions). Stop the real Ollama first (systemctl stop ollama).

  python3 scripts/fake-ollama.py --models qwen3:1.7b
  python3 scripts/fake-ollama.py --pull-seconds 20 --fail-pull qwen3:4b
"""
import argparse
import json
import re
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

LOCK = threading.Lock()
MODELS = []
ARGS = None


def sources_of(prompt):
    """[(id, title, text)] from the 'Sources:' part of an AI Overview question."""
    part = prompt.split("\nSources:\n", 1)[-1]
    found = []
    for m in re.finditer(r"\n\[(\d+)\] ([^\n]*)\n(.*?)(?=\n\n\[\d+\] |\Z)", "\n" + part, re.S):
        found.append((int(m.group(1)), m.group(2).strip(), m.group(3).strip()))
    return found


def overview_reply(prompt):
    claims = []
    for sid, title, text in sources_of(prompt)[:2]:
        words = text.split()
        if len(words) < 4:
            continue
        evidence = " ".join(words[: min(10, len(words))])
        # Backed: the app name plus the passage's own words.
        claims.append({"source_id": sid, "evidence": evidence, "text": f"{title}: {evidence}"})
    if claims:
        first = claims[0]
        # Not backed by its (real) passage: Appmenu drops it and counts it.
        claims.append({"source_id": first["source_id"], "evidence": first["evidence"],
                       "text": "Edits 8K videos with cloud rendering"})
        # A passage that is not in the source at all: rejected.
        claims.append({"source_id": first["source_id"], "evidence": "The best app in the world",
                       "text": "The best app in the world"})
    return json.dumps({"claims": claims})


class Handler(BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        print("fake-ollama:", self.command, self.path)

    def send_json(self, value, status=200):
        body = json.dumps(value).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def body(self):
        n = int(self.headers.get("Content-Length") or 0)
        try:
            return json.loads(self.rfile.read(n) or b"{}")
        except ValueError:
            return {}

    def do_GET(self):
        if self.path == "/api/tags":
            with LOCK:
                models = [{"name": m, "model": m, "size": 1_400_000_000} for m in MODELS]
            self.send_json({"models": models})
        else:
            self.send_json({"error": "not found"}, 404)

    def do_POST(self):
        req = self.body()
        if self.path == "/api/pull":
            self.pull(req.get("model") or req.get("name") or "")
        elif self.path == "/api/chat":
            self.chat(req)
        elif self.path == "/api/generate":
            self.send_json({"model": req.get("model"), "done": True, "done_reason": "unload"})
        else:
            self.send_json({"error": "not found"}, 404)

    def chat(self, req):
        model = req.get("model", "")
        with LOCK:
            installed = model in MODELS
        if not installed:
            self.send_json({"error": f'model "{model}" not found, try pulling it first'}, 404)
            return
        prompt = "\n".join(m.get("content", "") for m in req.get("messages", []))
        time.sleep(ARGS.answer_seconds)
        if "Reply with the single word OK" in prompt:
            content = "OK"
        else:
            content = overview_reply(prompt)
        self.send_json({"model": model, "message": {"role": "assistant", "content": content}, "done": True})

    def pull(self, model):
        self.send_response(200)
        self.send_header("Content-Type", "application/x-ndjson")
        self.end_headers()

        def line(value):
            self.wfile.write((json.dumps(value) + "\n").encode())
            self.wfile.flush()

        try:
            line({"status": "pulling manifest"})
            if model in ARGS.fail_pull:
                line({"error": "pull model manifest: file does not exist"})
                return
            layers = [("sha256:aaaa", 1_300_000_000), ("sha256:bbbb", 120_000_000)]
            steps = 40
            for digest, total in layers:
                for i in range(steps + 1):
                    line({"status": f"pulling {digest[7:]}", "digest": digest,
                          "total": total, "completed": total * i // steps})
                    time.sleep(ARGS.pull_seconds / (2 * steps))
            line({"status": "verifying sha256 digest"})
            line({"status": "writing manifest"})
            with LOCK:
                if model not in MODELS:
                    MODELS.append(model)
            line({"status": "success"})
        except (BrokenPipeError, ConnectionResetError):
            # Appmenu cancelled: like Ollama, keep nothing and stop.
            print("fake-ollama: pull of", model, "cancelled by the client")


def main():
    global ARGS
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--models", nargs="*", default=[], help="models installed at start")
    p.add_argument("--pull-seconds", type=float, default=12, help="how long a download takes")
    p.add_argument("--answer-seconds", type=float, default=1.5, help="how long an answer takes")
    p.add_argument("--fail-pull", nargs="*", default=[], help="models whose download fails")
    p.add_argument("--port", type=int, default=11434)
    ARGS = p.parse_args()
    MODELS.extend(ARGS.models)
    server = ThreadingHTTPServer(("127.0.0.1", ARGS.port), Handler)
    print(f"fake-ollama on 127.0.0.1:{ARGS.port}, models: {MODELS or 'none'}")
    server.serve_forever()


if __name__ == "__main__":
    main()
