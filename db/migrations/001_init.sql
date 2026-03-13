CREATE TABLE users (
  id UUID PRIMARY KEY,
  phone_e164 TEXT UNIQUE NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE chats (
  id UUID PRIMARY KEY,
  chat_type TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE chat_members (
  chat_id UUID NOT NULL REFERENCES chats(id),
  user_id UUID NOT NULL REFERENCES users(id),
  role TEXT NOT NULL DEFAULT 'member',
  joined_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  PRIMARY KEY (chat_id, user_id)
);

CREATE TABLE messages (
  message_id UUID NOT NULL,
  chat_id UUID NOT NULL REFERENCES chats(id),
  sender_id UUID NOT NULL REFERENCES users(id),
  recipient_id UUID,
  encrypted_payload BYTEA NOT NULL,
  media_object_key TEXT,
  state TEXT NOT NULL CHECK (state IN ('sent','delivered','read','failed')),
  created_at TIMESTAMPTZ NOT NULL,
  PRIMARY KEY (chat_id, created_at, message_id)
) PARTITION BY RANGE (created_at);

CREATE TABLE spam_scores (
  user_id UUID PRIMARY KEY REFERENCES users(id),
  score INT NOT NULL DEFAULT 0,
  level TEXT NOT NULL DEFAULT 'low',
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE safety_reports (
  id UUID PRIMARY KEY,
  reporter_id UUID NOT NULL REFERENCES users(id),
  target_user_id UUID NOT NULL REFERENCES users(id),
  category TEXT NOT NULL CHECK (category IN ('scam','spam','fake_business','harassment','suspicious_links')),
  status TEXT NOT NULL DEFAULT 'pending',
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
