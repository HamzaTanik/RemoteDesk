# Architecture

This document provides a high-level overview of the OpenP2P system architecture.

## Components

- **Client:** A Tauri-based desktop application (Rust + Svelte/React) responsible for screen capture, rendering, user input, and WebRTC communication.
- **Signaling Server:** A Rust (axum) WebSocket server that helps clients find and connect to each other (peer discovery). It does not see any media or control data.
- **TURN/STUN Server (coturn):** A relay server used when a direct P2P connection cannot be established between clients.

## Connection Flow

Here is the connection flow, from discovery to a stable P2P session, including the TURN fallback mechanism.

```mermaid
sequenceDiagram
    participant ClientA as "Client A (Controller)"
    participant Signaling
    participant TURN
    participant ClientB as "Client B (Host)"

    ClientA->>Signaling: Register with Device ID
    ClientB->>Signaling: Register with Device ID

    ClientA->>Signaling: Request to connect to Client B
    Signaling-->>ClientB: Forward connection request from A
    ClientB-->>Signaling: Accept connection (sends ICE candidates)
    Signaling-->>ClientA: Forward acceptance and B's ICE candidates

    ClientA-->>ClientB: Attempt P2P connection (via STUN/ICE)

    alt P2P Connection Successful
        ClientA->>ClientB: Secure E2EE channel established
        Note right of ClientB: Media and control data flows directly
    else P2P Connection Fails
        ClientA->>TURN: Allocate relay address
        TURN-->>ClientA: Relay address allocated
        ClientA-->>Signaling: Send relay candidate to B
        Signaling-->>ClientB: Forward relay candidate
        ClientA->>TURN: Send data for B
        TURN->>ClientB: Forward data from A
        Note over ClientA, ClientB: All data is relayed through TURN
    end
```
