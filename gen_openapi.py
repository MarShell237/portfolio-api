#!/usr/bin/env python3
"""Usage : python3 gen_openapi.py src/api.rs > openapi.json"""
import json, re, sys

TOKEN = re.compile(r'//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\])*"|::|\w+|\S', re.S)
METHODS = {"get", "post", "put", "patch", "delete", "head"}

def routes(source):
    t = [x for x in TOKEN.findall(source) if not x.startswith(("//", "/*"))]
    depth, prefixes, found = 0, [], []   # prefixes : (profondeur, chemin)
    for i, x in enumerate(t):
        if x in "([{":
            depth += 1
        elif x in ")]}":
            depth -= 1
        while prefixes and (depth < prefixes[-1][0] or
                            (x in (",", ";") and depth == prefixes[-1][0])):
            prefixes.pop()
        if x in ("scope", "resource") and t[i+1:i+2] == ["("] and t[i+2].startswith('"'):
            prefixes.append((depth, t[i+2][1:-1]))
        if x in METHODS and t[i+1:i+3] == ["(", ")"] and t[i-1] != ".":
            start = i - 2 if t[i-2:i] == ["web", "::"] else i   # get() ou web::get()
            parts = [p for _, p in prefixes]
            if t[start-1] == "," and t[start-2].startswith('"'):   # .route("x", get()...)
                parts.append(t[start-2][1:-1])
            path = "/" + "/".join(p.strip("/") for p in parts if p.strip("/"))
            handler, j = [], i + 3
            while j < len(t) - 2 and t[j] != ";":
                if t[j] == "to" and t[j+1] == "(":
                    k = j + 2
                    while k < len(t) and t[k] != ")":
                        handler.append(t[k]); k += 1
                    break
                j += 1
            found.append((x, path, "".join(handler)))
    return found

def openapi(found):
    paths = {}
    for method, path, handler in found:
        path = re.sub(r"\{(\w+):[^/]*\}", r"{\1}", path)   # {id:\d+} -> {id}
        parts = [p for p in path.split("/") if p and not p.startswith("{") and p != "api" and not re.fullmatch(r"v\d+", p)]
        op = {
            "summary": handler or path,
            "tags": [parts[0] if parts else "default"],
            "responses": {"200": {"description": "OK"}},
        }
        params = re.findall(r"\{(\w+)\}", path)
        if params:
            op["parameters"] = [{"name": n, "in": "path", "required": True,
                                 "schema": {"type": "string"}} for n in params]
        paths.setdefault(path, {})[method] = op
    return {"openapi": "3.0.3", "info": {"title": "Mon API", "version": "1.0.0"}, "paths": paths}

if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    with open(sys.argv[1], encoding="utf-8") as f:
        found = routes(f.read())
    print(f"{len(found)} route(s) trouvée(s)", file=sys.stderr)
    print(json.dumps(openapi(found), indent=2, ensure_ascii=False))
