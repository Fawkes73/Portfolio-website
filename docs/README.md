# BharatChat Platform

## Project overview
BharatChat is a production-grade messaging platform inspired by WhatsApp and optimized for Indian users. The architecture is core-first: all product capabilities (safety, parental controls, business messaging, channels) are implemented on top of five foundational systems.

## Technology stack
- Backend: Rust + Axum + Tokio
- Data: PostgreSQL, Redis
- Streaming: Apache Kafka
- Object storage: MinIO
- Realtime: WebSockets
- Calls: WebRTC integration points
- Mobile: React Native + TypeScript + Material-inspired design
- Observability: Prometheus, Grafana, OpenTelemetry
- Runtime: Docker Compose (local), Kubernetes (production)

## Run locally
```bash
cd infrastructure
docker compose up --build
```

Then verify gateway health:
```bash
curl http://localhost:8080/health
```

## High-level platform explanation
1. Clients encrypt payloads on-device and send encrypted blobs to the messaging gateway.
2. Gateway validates session + routes in real time.
3. Encrypted message is persisted in partitioned PostgreSQL storage and optionally references MinIO media.
4. Kafka emits message lifecycle events.
5. Workers and secondary services consume events to drive delivery, notifications, moderation, and analytics.
