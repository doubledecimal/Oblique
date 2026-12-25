"""Runs code for Oblique: one JSON request per line in, one JSON reply per line out."""

import contextlib
import io
import json
import sys
import traceback

namespace = {"__name__": "__main__"}


def run(code):
    output = io.StringIO()
    with contextlib.redirect_stdout(output), contextlib.redirect_stderr(output):
        try:
            exec(code, namespace)
        except Exception:
            traceback.print_exc()
        return output.getvalue()


for line in sys.stdin:
    request = json.loads(line)
    reply = {"output": run(request["code"])}
    print(json.dumps(reply), flush=True)
