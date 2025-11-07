# Production Deployment

This guide covers deploying the OpenP2P backend services (Signaling and TURN) for production use.

## Using Docker Compose

The easiest way to deploy the services is with Docker Compose.

1. **Prerequisites:**
   - A server with Docker and Docker Compose installed.
   - A public IP address.

2. **Configuration:**
   - Copy `infra/.env.example` to `infra/.env` and customize the values.
   - Configure your `infra/coturn/coturn.conf` file, especially the `realm` and `external-ip`.

3. **Run the services:**
   ```bash
   cd infra
   docker compose up -d
   ```

## Using Kubernetes

For scalable deployments, we provide Kubernetes manifests.

1. **Prerequisites:**
   - A running Kubernetes cluster.
   - `kubectl` configured to connect to your cluster.

2. **Deployment:**
   - Apply the manifests in the `infra/k8s` directory.
   ```bash
   kubectl apply -f infra/k8s
   ```
