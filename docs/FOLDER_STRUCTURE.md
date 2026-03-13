# Repository Structure

- `backend/` Rust workspace for core systems + secondary services.
  - `core/messaging-gateway/` WebSocket ingress, routing, ack, retry orchestration.
  - `core/encryption-system/` Key registry and encryption metadata service contracts.
  - `core/message-storage/` Persistence abstractions for encrypted message history.
  - `core/spam-detection/` Risk scoring primitives and enforcement policies.
  - `core/connection-manager/` Session/presence state logic with Redis.
  - `services/*` Product services built on top of core event streams.
  - `shared/common` Shared domain models and errors.
  - `shared/events` Event contracts (Kafka payload schemas).
- `mobile/react-native-app/` React Native TypeScript client scaffold.
- `infrastructure/docker/` Container build assets.
- `infrastructure/docker-compose.yml` Local self-hosted stack.
- `infrastructure/kubernetes/` Production deployment manifests.
- `infrastructure/postman/` API collection for local validation.
- `db/migrations/` PostgreSQL schema migrations.
- `docs/` Architecture and onboarding documents.
- `.github/workflows/` CI/CD automation.
