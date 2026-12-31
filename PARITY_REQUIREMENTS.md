# Parity Requirements — McRust

Master prompt §1/§7/§12 apply in full: preserve overflow/narrowing,
float/NaN behaviour, division/remainder semantics, identity vs equality,
null behaviour, init order, dispatch, exceptions, collection order,
hashing, RNG streams, threading assumptions, serialization formats and
enum ordinals wherever the original exhibits them. Differential tests
against the Java reference are required where legally/technically
possible; host Java 17 cannot run the Java 25 client, so the oracle
strategy is an open item recorded in AUDIT_REPORT.md — tolerances must be
explicit, never silent.
