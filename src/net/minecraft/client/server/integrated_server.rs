//! Traces `net/minecraft/client/server/IntegratedServer`.
//! NOT_STARTED: trace/decision only (DECISIONS.md C8), not ported.
//! C8 trace-only file for
//! `net.minecraft.client.server.IntegratedServer`.
//!
//! NOT PORTED in the playable base, by the DECISIONS.md C8
//! integrated-server decision: OG spins this server on its
//! own thread and connects the client over a memory channel
//! with handshake/play packets; the base runs the C3-C7
//! systems in-process instead. This file exists so the
//! decision is traceable from the class destination; it
//! contains no server behaviour and must not be read as one.
//! Porting lands with Phase 12 networking + server level.

/// Marker recording the honest status of this class in C8.
pub const PORTED_IN_BASE: bool = false;
