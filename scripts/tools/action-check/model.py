"""A stand-in for a model: first it writes a file, then it says that it did."""
import http.server
import json


class Model(http.server.BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_POST(self):
        asked = json.loads(self.rfile.read(int(self.headers["content-length"])))
        if asked["messages"][-1]["role"] == "tool":
            part, why = {"role": "assistant", "content": "I wrote hello.txt.\n::error::made up"}, "stop"
        else:
            args = json.dumps({"path": "hello.txt", "content": "made in CI\n"})
            call = {"index": 0, "id": "c1", "type": "function", "function": {"name": "write_file", "arguments": args}}
            part, why = {"role": "assistant", "content": None, "tool_calls": [call]}, "tool_calls"
        stream = asked.get("stream") is True
        body = json.dumps({
            "choices": [{"index": 0, "delta" if stream else "message": part, "finish_reason": why}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 2, "total_tokens": 12},
        })
        self.send_response(200)
        self.send_header("content-type", "text/event-stream" if stream else "application/json")
        self.end_headers()
        self.wfile.write((f"data: {body}\n\ndata: [DONE]\n\n" if stream else body).encode())


http.server.ThreadingHTTPServer(("127.0.0.1", 8123), Model).serve_forever()
