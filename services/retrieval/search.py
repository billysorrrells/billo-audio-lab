#!/usr/bin/env python3
"""Search the local concept/case index. Usage: search.py "query" [--cases]"""
import os, re, sqlite3, sys

DB = os.path.join(os.path.dirname(os.path.abspath(__file__)), "index.db")
args = [a for a in sys.argv[1:] if not a.startswith("--")]
table = "cases" if "--cases" in sys.argv else "concepts"
q = " ".join(args).strip()
terms = re.findall(r"[A-Za-z0-9]+", q)
fts = " OR ".join(terms) if terms else q
if not q:
    print('usage: search.py "query" [--cases]')
    sys.exit(2)
con = sqlite3.connect(DB)
try:
    rows = con.execute(
        f"select id, {'prompt' if table=='cases' else 'label'}, {'gold' if table=='cases' else 'definition'}, bm25({table}) as score "
        f"from {table} where {table} match ? order by score limit 5",
        (fts,),
    ).fetchall()
except sqlite3.OperationalError as e:
    print("search error:", e)
    sys.exit(1)
if not rows:
    print("no matches")
for rid, title, body, score in rows:
    print(f"{rid}\t{title}\t{score:.3f}\t{body[:110]}")
