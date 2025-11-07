# Developer Installation

This guide explains how to set up the development environment for OpenP2P on Windows, macOS, and Linux.

## Prerequisites

- **Rust:** Install from [rust-lang.org](https://www.rust-lang.org/tools/install)
- **Node.js:** Install from [nodejs.org](https://nodejs.org/)
- **Tauri Prerequisites:** Follow the Tauri guide for your OS: [tauri.app/v1/guides/getting-started/prerequisites](https://tauri.app/v1/guides/getting-started/prerequisites)
- **Docker & Docker Compose:** For running backend services.

## Setup

1. **Clone the repository:**
   ```bash
   git clone https://github.com/your-repo/openp2p.git
   cd openp2p
   ```

2. **Run the development environment:**
   This command will start the signaling server, TURN server, and the client application in development mode.
   ```bash
   make dev
   ```
   Alternatively, use the script:
   ```bash
   ./scripts/dev.sh
   ```
