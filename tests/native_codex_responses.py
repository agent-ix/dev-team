"""Loopback Responses input for the native Codex Stop check."""

from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import threading


TOKEN = "synthetic-native-stop-token"
MODEL = "native-stop-model"


def response_stream(index, text):
    part = {"type": "output_text", "text": text, "annotations": []}
    message = {
        "type": "message", "id": f"msg_{index}", "role": "assistant", "phase": "final_answer",
        "status": "completed", "content": [part],
    }
    response = {
        "id": f"resp_{index}", "object": "response", "created_at": 0,
        "status": "in_progress", "model": MODEL, "output": [],
    }
    events = [
        {"type": "response.created", "response": response},
        {"type": "response.output_item.added", "output_index": 0,
         "item": dict(message, content=[], status="in_progress")},
        {"type": "response.content_part.added", "output_index": 0, "content_index": 0,
         "item_id": message["id"], "part": dict(part, text="")},
        {"type": "response.output_text.delta", "output_index": 0, "content_index": 0,
         "item_id": message["id"], "delta": text},
        {"type": "response.output_text.done", "output_index": 0, "content_index": 0,
         "item_id": message["id"], "text": text},
        {"type": "response.content_part.done", "output_index": 0, "content_index": 0,
         "item_id": message["id"], "part": part},
        {"type": "response.output_item.done", "output_index": 0, "item": message},
        {"type": "response.completed", "response": dict(
            response, status="completed", output=[message],
            usage=dict(input_tokens=10, output_tokens=10, total_tokens=20),
        )},
    ]
    return "".join(
        f'event: {event["type"]}\ndata: {json.dumps(dict(event, sequence_number=number))}\n\n'
        for number, event in enumerate(events)
    ).encode()


def continuation_stage(body, refusal_reasons):
    for item in reversed(body.get("input", [])):
        content = item.get("content", [])
        if isinstance(content, str):
            content = [{"text": content}]
        for part in reversed(content):
            text = part.get("text", "").strip()
            if text.startswith('<hook_prompt hook_run_id="stop:') and text.endswith("</hook_prompt>"):
                return next((index for index, reason in enumerate(refusal_reasons, 1) if reason in text), None)
    return 0


@contextmanager
def model_server(answers, refusal_reasons):
    received = []

    class Handler(BaseHTTPRequestHandler):
        def setup(self):
            self.request.settimeout(5)
            super().setup()

        def log_message(self, fmt, *args):
            pass

        def do_POST(self):
            if self.path != "/v1/responses":
                self.send_error(404)
                return
            if self.headers.get("Authorization") != f"Bearer {TOKEN}":
                self.send_error(401)
                return
            size = int(self.headers.get("Content-Length", 0))
            if not 0 < size <= 2_000_000:
                self.send_error(413)
                return
            request = json.loads(self.rfile.read(size))
            stage = continuation_stage(request, refusal_reasons)
            if request.get("model") != MODEL or stage is None or len(received) >= 8:
                self.send_error(409, "Unexpected model or native continuation")
                return
            received.append(stage)
            data = response_stream(stage, answers[stage])
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

    with HTTPServer(("127.0.0.1", 0), Handler) as server:
        thread = threading.Thread(target=server.serve_forever)
        thread.start()
        try:
            yield f"http://127.0.0.1:{server.server_port}/v1", received
        finally:
            server.shutdown()
            thread.join()
