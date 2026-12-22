#!/usr/bin/env python3
"""Build a local SQLite FTS5 index over concepts and gold cases."""
import json, os, sqlite3

BASE = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DB = os.path.join(os.path.dirname(os.path.abspath(__file__)), "index.db")

concepts = [json.loads(l) for l in open(os.path.join(BASE, "knowledge/concepts.jsonl")) if l.strip()]
cases = [json.loads(l) for l in open(os.path.join(BASE, "eval/gold_cases.jsonl")) if l.strip()]

if os.path.exists(DB):
    os.remove(DB)
con = sqlite3.connect(DB)
con.execute("create virtual table concepts using fts5(id unindexed, label, definition, measure, fix, tokenize='porter')")
for c in concepts:
    con.execute("insert into concepts values (?,?,?,?,?)",
                (c["id"], c["label"], c["definition"], c.get("measure", ""), c.get("fix", "")))
con.execute("create virtual table cases using fts5(id unindexed, prompt, gold, tokenize='porter')")
for c in cases:
    con.execute("insert into cases values (?,?,?)", (c["id"], c["prompt"], c["gold"]))
con.commit()
con.close()
print(f"indexed {len(concepts)} concepts, {len(cases)} cases -> {DB}")
