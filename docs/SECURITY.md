# Security

OpenP2P is designed with security as a primary goal. This document outlines the security model, with a focus on end-to-end encryption (E2EE).

## End-to-End Encryption (E2EE)

All session data, including screen sharing, keyboard/mouse control, file transfers, and chat, is end-to-end encrypted. The signaling server and TURN relay servers cannot decrypt the traffic.

- **Key Exchange:** We use X25519 for Diffie-Hellman key exchange. Keys are generated on the client-side and are never exposed to the signaling server.
- **Encryption:** We use an application-layer encryption protocol similar to SFrame on top of WebRTC's standard DTLS/SRTP. This ensures that even the relay server (coturn) cannot access the raw media or data channel contents.

## Threat Model

- **Signaling Server:** A compromised signaling server could potentially perform a man-in-the-middle (MitM) attack during the initial handshake. To mitigate this, we are exploring certificate pinning or a trust-on-first-use (TOFU) model in future versions.
- **TURN Server:** A compromised TURN server could observe encrypted traffic but cannot decrypt it. It could, however, disrupt service.
- **Client:** The client is the most sensitive component. A compromised client could access all data. It is crucial to keep the client application updated and to download it only from official sources.
