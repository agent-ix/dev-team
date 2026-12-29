"""Loopback Responses input for the native Codex Stop check."""

from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import threading
import time


TOKEN = "synthetic-native-stop-token"
MODEL = "native-stop-model"


def native_refusals(hooks_path):
    rollouts = list(hooks_path.parent.glob("sessions/*/*/*/rollout-*.jsonl"))
    if len(rollouts) != 1:
        return []
    result = []
    with rollouts[0].open() as rollout:
        for line in rollout:
            if not line.endswith("\n"):
                break
            row = json.loads(line)
            if row["type"] != "event_msg" or row["payload"]["type"] != "item_completed":
                continue
            item = row["payload"]["item"]
            if item["type"] == "HookPrompt":
                result.extend(
                    fragment["text"] for fragment in item["fragments"]
                    if fragment["hookRunId"] == f"stop:0:{hooks_path}"
                )
    return result


def saw_native_feedback(hooks_path, expected):
    deadline = time.monotonic() + 3
    while time.monotonic() < deadline:
        observed = native_refusals(hooks_path)
        if len(observed) == len(expected) and all(marker in text for marker, text in zip(expected, observed)):
            return True
        time.sleep(0.1)
    return False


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


@contextmanager
def model_server(hooks_path, stages):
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
            index = len(received)
            if request.get("model") != MODEL or index >= len(stages):
                self.send_error(409, "Unexpected model or extra continuation")
                return
            expected_feedback, answer = stages[index]
            if not saw_native_feedback(hooks_path, [stage[0] for stage in stages[1:index + 1]]):
                self.send_error(409, "Expected native Stop feedback before this continuation")
                return
            received.append(expected_feedback)
            data = response_stream(index, answer)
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
