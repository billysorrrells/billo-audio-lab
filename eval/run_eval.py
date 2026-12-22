#!/usr/bin/env python3
"""Validate the gold set and score answers when provided.

No model run is fabricated: without --answers the report status is not_run.
"""
import json, os, re, sys

BASE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CASES = os.path.join(BASE, "eval/gold_cases.jsonl")
OUT = os.path.join(BASE, "reports/eval_report.json")

cases = [json.loads(l) for l in open(CASES) if l.strip()]
required = {"id", "task", "prompt", "gold", "rubric"}
problems = []
for c in cases:
    missing = required - set(c)
    if missing:
        problems.append({"id": c.get("id", "?"), "missing": sorted(missing)})

answers_path = None
if "--answers" in sys.argv:
    i = sys.argv.index("--answers")
    answers_path = sys.argv[i + 1] if i + 1 < len(sys.argv) else None

def tokens(s):
    return set(re.findall(r"[a-z0-9]+", s.lower()))

report = {
    "cases": len(cases),
    "integrity_problems": problems,
    "status": "not_run",
    "note": "No model answers supplied; no scores are claimed.",
    "scores": [],
}

if answers_path and os.path.exists(answers_path):
    answers = {json.loads(l)["id"]: json.loads(l).get("answer", "") for l in open(answers_path) if l.strip()}
    passed = 0
    for c in cases:
        a = answers.get(c["id"], "")
        gold_t = tokens(c["gold"])
        ans_t = tokens(a)
        overlap = len(gold_t & ans_t) / max(1, len(gold_t))
        ok = overlap >= 0.35 and len(ans_t) > 0
        passed += 1 if ok else 0
        report["scores"].append({"id": c["id"], "overlap": round(overlap, 3), "pass": ok})
    report["status"] = "scored"
    report["note"] = "Keyword-overlap heuristic only; independent expert review still required."
    report["passed"] = passed
    report["pass_rate"] = round(passed / len(cases), 3)

os.makedirs(os.path.dirname(OUT), exist_ok=True)
json.dump(report, open(OUT, "w"), indent=2)
print(json.dumps(report, indent=2))
