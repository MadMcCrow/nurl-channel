"""Tiny local "channel" server for the offline test.

usage: server.py <root> <port-file>

GET/HEAD /channel/nixexprs.tar.xz  -> 302 to /releases/<N>/nixexprs.tar.xz
                                      where N is the content of <root>/current
anything else                      -> static file from <root>
"""
import http.server
import os
import sys

root, port_file = sys.argv[1], sys.argv[2]


class Handler(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=root, **kwargs)

    def _redirect(self):
        with open(os.path.join(root, "current")) as f:
            release = f.read().strip()
        host = self.headers.get("Host", "127.0.0.1")
        self.send_response(302)
        self.send_header("Location", f"http://{host}/releases/{release}/nixexprs.tar.xz")
        self.send_header("Content-Length", "0")
        self.end_headers()

    def do_GET(self):
        if self.path == "/channel/nixexprs.tar.xz":
            return self._redirect()
        return super().do_GET()

    def do_HEAD(self):
        if self.path == "/channel/nixexprs.tar.xz":
            return self._redirect()
        return super().do_HEAD()

    def log_message(self, *args): #pyright: ignore reportIncompatibleMethodOverride
        pass


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
with open(port_file, "w") as f:
    f.write(str(server.server_address[1]))
server.serve_forever()
