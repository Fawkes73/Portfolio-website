# Core Architecture

```mermaid
flowchart LR
  clientA[Client A] -->|E2EE payload| gateway[1. Messaging Gateway]
  gateway --> storage[3. Message Storage]
  gateway --> kafka[(Kafka Event Bus)]
  gateway --> conn[5. Connection Management\nRedis]
  storage --> minio[(MinIO)]
  kafka --> spam[4. Spam Detection]
  kafka --> services[Secondary Services]
  clientB[Client B] <-->|WS Delivery| gateway
  keys[2. Encryption System\nPublic key registry] <--> gateway
```

## 1) Messaging Gateway
- Axum WebSocket gateway with horizontal scaling behind load balancer.
- Handles routing, ack fanout, ordering metadata, and retry handoff via Kafka.

## 2) Encryption System
- Signal-inspired components: identity keys, signed prekeys, one-time prekeys, session bootstrap.
- Server stores only public key material and device metadata.
- Key rotation supported via periodic prekey refresh jobs.

## 3) Message Storage
- Partitioning strategy: `(chat_id, timestamp)` for timeline retrieval and scalable write throughput.
- Lifecycle state model: `sent`, `delivered`, `read`, `failed`.
- Media references stored as MinIO object keys.

## 4) Spam Detection
- Risk score built from velocity, unknown-contact ratio, suspicious URLs, and validated reports.
- Enforcement ladder: low (normal), medium (warning), high (limits), extreme (suspension).

## 5) Connection Management
- Redis-backed online session registry and heartbeat tracking.
- Device-level reconnect tracking and presence projection.

## Secondary services
Auth, presence, notifications, moderation, community, business, and ad services are decoupled from core and consume event streams.
