# Message Delivery Flow

```mermaid
sequenceDiagram
  participant A as User A App
  participant G as Messaging Gateway
  participant C as Connection Manager
  participant S as Message Storage
  participant K as Kafka
  participant W as Delivery Worker
  participant B as User B App

  A->>A: Encrypt message on-device
  A->>G: WebSocket send(encrypted payload)
  G->>C: Validate active session + device
  C-->>G: Session valid
  G->>S: Persist encrypted payload (state=sent)
  G->>K: Emit MessageStoredEvent
  K->>W: Consume delivery event
  W->>G: Request delivery to recipient session
  G->>B: Push encrypted payload
  B-->>G: Delivery acknowledgment
  G->>S: Update state=delivered/read
  alt recipient offline
    W->>K: Schedule retry with backoff
    G->>S: Update state=failed (temporary)
  end
```

## Retry strategy
- Exponential backoff with jitter: 1s, 5s, 25s, 2m.
- Max attempt threshold before dead-letter topic.
- On reconnect event, pending messages are retried immediately.
