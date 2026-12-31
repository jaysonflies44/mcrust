# AGENTS.md — McRust strict rules

The master prompt (`MASTER_PROMPT.md`) governs always. In short:

- The supplied 26.4.1 client JAR is the source of truth. Preserve original
  behaviour, quirks, ordering and edge cases; never silently fix or fake.
- Follow phases first: A audit → B minimum foundation → C
  FIRST_PLAYABLE_BASE → stop before D unless Jayson says otherwise.
- One traceable Rust file per Java class, mirroring the JAR package tree
  (PACKAGE_TREE.md). No monolithic main.rs, no bulk skipping.
- Before porting a class: decompile it individually, check bytecode,
  read the whole class and its dependencies (prompt §4/§6). Decompiled
  output stays local under research/decompiled/ — never in docs/zips.
- Honest statuses only (port-ledger.json / phase-ledger.json). A file
  existing, compiling, or launching proves nothing about parity.
- Never invent classes, methods, URLs, commands, or test results.
  Unverified = recorded as unverified/blocked with the exact gap.
- Bounded work units; update ledgers + known differences every change;
  run relevant tests and record real results.
- Proprietary JAR/assets/decompiled source: local research only, never
  redistributed. Assets come from official Mojang endpoints with hash
  verification, cached outside the source tree.
- Take time; quality over speed. Report blockers plainly.

- **Gate rule (B5):** no bounded task is reported done until
  `python3 tools/gate.py` passes (fmt/build/test/clippy/Android
  check+clippy/verify_audit/ledger_check) and port-ledger.json,
  phase-ledger.json, PORT_STATUS.md, UNIMPLEMENTED.md and
  KNOWN_DIFFERENCES.md are updated with the task's real evidence.
  Parent phase statuses are computed from children, never promoted
  by hand (tools/ledger_check.py enforces this).
