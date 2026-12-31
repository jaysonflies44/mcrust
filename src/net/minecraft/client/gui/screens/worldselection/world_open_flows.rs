//! C8 trace of `...worldselection.WorldOpenFlows` +
//! `Minecraft.doWorldLoad` (tools/evidence_c8.py) and the
//! DECISIONS.md integrated-server decision. This module
//! records the OG flow steps; the base implements the
//! in-process subset and does NOT pretend to run an
//! IntegratedServer or packet connection.

/// OG local-world open steps, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OgOpenStep {
    /// GenericMessageScreen selectWorld.data_read.
    ReadWorldData,
    /// LevelStorageAccess + pack repository + WorldStem.
    LoadWorldStem,
    /// MinecraftServer.spin(IntegratedServer) own thread.
    SpinIntegratedServer,
    /// Wait isReady, LevelLoadingScreen progress.
    WaitServerReady,
    /// Connection.connectToLocalServer(memory channel).
    MemoryChannelConnect,
    /// ClientHandshakePacketListenerImpl + ServerboundHelloPacket.
    HandshakeHello,
    /// ClientLevel/LocalPlayer from clientbound packets.
    PlayStateSync,
}

pub const OG_OPEN_STEPS: [OgOpenStep; 7] = [
    OgOpenStep::ReadWorldData,
    OgOpenStep::LoadWorldStem,
    OgOpenStep::SpinIntegratedServer,
    OgOpenStep::WaitServerReady,
    OgOpenStep::MemoryChannelConnect,
    OgOpenStep::HandshakeHello,
    OgOpenStep::PlayStateSync,
];

/// What the playable base actually does instead (DECISIONS.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BaseOpenMode {
    /// C3-C7 systems in the client process; no server thread,
    /// no packets, no multiplayer claim. Phase 12 replaces it.
    InProcessSubset,
}

pub const BASE_OPEN_MODE: BaseOpenMode = BaseOpenMode::InProcessSubset;
