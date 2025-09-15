import os
from flask import request, abort
from functools import wraps
import inspect


def expect_header_key(f):
    if inspect.iscoroutinefunction(f):
        @wraps(f)
        async def decorator_async(*args, **kwargs):
            header_key = request.headers.get("x-secret-key")
            environ_key = os.environ.get("SECRET_KEY", None)
            if environ_key and environ_key == header_key:
                return await f(*args, **kwargs)
            abort(403)
        return decorator_async

    @wraps(f)
    def decorator(*args, **kwargs):
        header_key = request.headers.get("x-secret-key")
        environ_key = os.environ.get("SECRET_KEY", None)
        if environ_key and environ_key == header_key:
            return f(*args, **kwargs)
        abort(403)
    return decorator
