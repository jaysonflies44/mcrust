#!/usr/bin/env python3
"""McRust ledger workflow check (B5, master prompt §11/§18/§19/§20.3).

Validates, without trusting any single document:
- port-ledger.json: class count vs counts_by_status, controlled status
  vocabulary, unique internal names + Rust destinations, TESTED_PARTIAL
  classes carry member accounting whose ported+deferred sums reconcile
  with the inventoried fields/methods, parity never ahead of evidence.
- phase-ledger.json: 19 parent phases / declared subphase total, unique
  subphase ids, controlled vocabulary, and every parent status equal to
  the status computed from its children (never manually promoted).
- Cross-document consistency: FIRST_PLAYABLE_BASE_PLAN.md B-task states
  vs PORT_STATUS.md (a DONE task is reported done, no stale "next"),
  ledger class counts as printed in PORT_STATUS.md, and Milestone C
  still not begun while B5 is the last completed B task.

This complements tools/verify_audit.py (which reconciles against the
JAR itself); gate.py runs both. Exits non-zero on any failure.
Run: python3 tools/ledger_check.py
"""
import collections
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
failures = []


def check(label, cond, detail=""):
    print(("PASS " if cond else "FAIL ") + label + (f" — {detail}" if detail else ""))
    if not cond:
        failures.append(label)


def load_json(name):
    with open(os.path.join(ROOT, name)) as handle:
        return json.load(handle)


def read(name):
    with open(os.path.join(ROOT, name)) as handle:
        return handle.read()


# --- port ledger -------------------------------------------------------
ledger = load_json("port-ledger.json")
classes = ledger["classes"]
vocab = set(ledger["status_vocabulary"])
counts = collections.Counter(c["status"] for c in classes)
check("port-ledger counts_by_status matches classes",
      dict(counts) == ledger["counts_by_status"],
      f"{dict(counts)} vs {ledger['counts_by_status']}")
check("port-ledger statuses in controlled vocabulary",
      set(counts) <= vocab, str(set(counts) - vocab))
check("port-ledger internal names unique",
      len({c["internal_name"] for c in classes}) == len(classes))
dests = [c["rust_destination"] for c in classes]
check("port-ledger rust destinations unique",
      len(set(dests)) == len(dests), f"{len(set(dests))} of {len(dests)}")
check("implementation/test/parity statuses in vocabulary",
      all(c[k] in vocab | {"NOT_STARTED"} for c in classes
          for k in ("implementation_status", "test_status", "parity_status")))
check("no parity claim without TESTED_PARTIAL-or-better implementation",
      all(c["parity_status"] == "NOT_STARTED"
          or c["implementation_status"] in ("TESTED_PARTIAL", "PARITY_VERIFIED")
          for c in classes))

tested = [c for c in classes if c["status"] == "TESTED_PARTIAL"]


def member_accounting(cls):
    """Any *_member_accounting record (b2_*, future tasks) counts."""
    for key, value in cls.items():
        if key.endswith("_member_accounting") and isinstance(value, dict):
            return value
    return None


def accounting_reconciles(cls):
    acct = member_accounting(cls)
    if acct is None:
        return False
    try:
        return (
            len(acct["fields_ported"]) + len(acct["fields_deferred"])
            == len(cls["fields"])
            and len(acct["methods_ported"]) + len(acct["methods_deferred"])
            == len(cls["methods"])
        )
    except (KeyError, TypeError):
        return False


check("every TESTED_PARTIAL class has reconciling member accounting",
      all(accounting_reconciles(c) for c in tested),
      f"{len(tested)} TESTED_PARTIAL classes")
check("TESTED_PARTIAL classes are implemented+tested partial, parity not started",
      all(c["implementation_status"] == "TESTED_PARTIAL"
          and c["test_status"] == "TESTED_PARTIAL"
          and c["parity_status"] == "NOT_STARTED" for c in tested))
check("INSPECTED classes claim no implementation",
      all(c["implementation_status"] == "NOT_STARTED"
          for c in classes if c["status"] == "INSPECTED"))

# --- phase ledger ------------------------------------------------------
phase = load_json("phase-ledger.json")
phases = phase["phases"]
phase_vocab = {"NOT_STARTED", "RESEARCHING", "IN_PROGRESS",
               "PARTIALLY_COMPLETE", "IMPLEMENTED_UNVERIFIED", "TESTED",
               "COMPLETE", "BLOCKED", "NOT_APPLICABLE"}
check("phase-ledger has 19 parent phases", len(phases) == 19, str(len(phases)))
subphases = [s for p in phases for s in p["subphases"]]
check("phase-ledger subphase total matches declaration",
      len(subphases) == phase["subphases"],
      f"{len(subphases)} vs {phase['subphases']}")
check("subphase ids unique",
      len({s["id"] for s in subphases}) == len(subphases))
check("phase/subphase statuses in controlled vocabulary",
      all(p["status"] in phase_vocab for p in phases)
      and all(s["status"] in phase_vocab for s in subphases))
check("subphase parent_phase matches containing phase",
      all(s["parent_phase"] == p["id"] for p in phases for s in p["subphases"]))


def computed_parent_status(children):
    statuses = [s["status"] for s in children]
    if all(s in ("COMPLETE", "NOT_APPLICABLE") for s in statuses):
        return "COMPLETE"
    if all(s == "NOT_STARTED" for s in statuses):
        return "NOT_STARTED"
    return "PARTIALLY_COMPLETE"


mismatched = [f"{p['id']}: recorded {p['status']} != computed "
              f"{computed_parent_status(p['subphases'])}"
              for p in phases
              if p["status"] != computed_parent_status(p["subphases"])]
check("every parent phase status is the computed child status",
      not mismatched, "; ".join(mismatched))
check("non-NOT_STARTED subphases carry evidence or remaining work",
      all(s["parity_evidence"] or s["remaining_work"]
          for s in subphases if s["status"] != "NOT_STARTED"))

# --- plan vs PORT_STATUS consistency ------------------------------------
plan = read("FIRST_PLAYABLE_BASE_PLAN.md")
status_doc = read("PORT_STATUS.md")
b_states = dict(re.findall(r"^- (B\d+): (DONE|NEXT|IN_PROGRESS)", plan, re.M))
check("plan declares B1-B5 states",
      set(b_states) == {"B1", "B2", "B3", "B4", "B5"}, str(b_states))
for task, state in sorted(b_states.items()):
    if state == "DONE":
        check(f"PORT_STATUS reports {task} done, not next",
              re.search(rf"\b{task}\b", status_doc) is not None
              and f"{task} next" not in status_doc
              and f"{task}: NEXT" not in status_doc)
    if state == "NEXT":
        check(f"PORT_STATUS reports {task} as next",
              f"{task} next" in status_doc or f"{task}: NEXT" in status_doc
              or f"{task} is next" in status_doc)
if b_states.get("B5") == "DONE":
    check("plan defines C3a+C3b+C4+C5+C6+C7+C8+C9 done and C10 host-pass partial",
          "C3a: DONE" in plan and "C3b: DONE" in plan
          and "C4: DONE" in plan and "C5: DONE" in plan
          and "C6: DONE" in plan and "C7: DONE" in plan and "C8: DONE" in plan and "C9: DONE" in plan and "C10: PARTIALLY_COMPLETE" in plan)
    check("PORT_STATUS states Milestone B verdict precisely",
          "Milestone B" in status_doc
          and ("PARTIALLY_COMPLETE" in status_doc or "COMPLETE" in status_doc))
    check("phase-ledger milestone B agrees B5 done",
          "B5" in phase["milestones"]["B_minimum_foundation"]
          and "B5 next" not in phase["milestones"]["B_minimum_foundation"],
          phase["milestones"]["B_minimum_foundation"])
    check("phase-ledger milestone C partial, C9 done, C10 host acceptance pass",
          phase["milestones"]["C_first_playable_base"].startswith("PARTIALLY_COMPLETE")
          and "C9 done" in phase["milestones"]["C_first_playable_base"]
          and "C10 host acceptance PASS" in phase["milestones"]["C_first_playable_base"],
          phase["milestones"]["C_first_playable_base"])

for status_name, count in sorted(counts.items()):
    formatted = f"{count:,}"
    check(f"PORT_STATUS prints ledger count for {status_name} ({formatted})",
          formatted in status_doc)

print()
if failures:
    print(f"ledger_check: {len(failures)} FAILURE(S): {', '.join(failures)}")
    sys.exit(1)
print(f"ledger_check: all checks passed "
      f"({len(classes)} classes, {dict(counts)}; "
      f"{len(phases)} phases, {len(subphases)} subphases; B states {b_states})")
