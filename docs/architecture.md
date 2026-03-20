# Horcrux Architecture

## Overview

Horcrux is a **distributed threshold secret vault** built on Shamir’s Secret Sharing. It separates responsibilities across independent components to ensure:

- No single point of compromise
- Fault tolerance under partial failure
- Minimal trust assumptions

The system follows a **coordinator + stateless workers** model.

---

## High-Level Architecture

```mermaid
flowchart LR
    CLI[CLI Client] -->|unlock request| Vault

    Vault -->|GET /share| H1[Holder 1]
    Vault -->|GET /share| H2[Holder 2]
    Vault -->|GET /share| H3[Holder 3]
    Vault -->|GET /share| HN[Holder N]

    H1 -->|share| Vault
    H2 -->|share| Vault
    H3 -->|share| Vault
    HN -->|share| Vault

    Vault -->|reconstruct| Core[Shamir Core]
    Core --> Vault

    Vault -->|hash output| CLI
```

---

## Core Components

### 1. horcrux-core (Cryptographic Engine)

Responsible for all mathematical operations:

- Finite field arithmetic (mod p)
- Shamir secret splitting `(k, n)`
- Lagrange interpolation (reconstruction)

#### Properties:

- Deterministic
- Stateless
- Pure computation (no I/O)

---

### 2. horcrux-holder (Share Node)

Each holder stores exactly **one share** of the secret.

#### Responsibilities:

- Serve share over HTTP (`GET /share`)
- Handle epoch-based refresh (`POST /refresh`)
- Maintain local state (epoch, share)

#### Guarantees:

- No knowledge of other holders
- No knowledge of `k` or `n`
- Cannot reconstruct the secret independently

---

### 3. horcrux-vault (Coordinator)

The Vault orchestrates reconstruction.

#### Responsibilities:

- Query holders for shares
- Validate responses
- Enforce threshold `(k)`
- Reconstruct secret in-memory
- Return hash of secret

#### Design Constraints:

- Does NOT store secrets persistently
- Does NOT cache shares
- Fails fast on insufficient or invalid data

---

### 4. horcrux-cli (User Interface)

Entry point for users.

#### Responsibilities:

- Accept user parameters (`k`, `epoch`, holders)
- Trigger vault logic
- Display result (hash / failure reason)

---

## Data Flow

### Unlock Flow

```mermaid
sequenceDiagram
    participant CLI
    participant Vault
    participant Holder1
    participant Holder2
    participant Holder3

    CLI->>Vault: unlock(k, epoch)

    Vault->>Holder1: GET /share
    Vault->>Holder2: GET /share
    Vault->>Holder3: GET /share

    Holder1-->>Vault: share (x1, y1)
    Holder2-->>Vault: share (x2, y2)
    Holder3-->>Vault: share (x3, y3)

    Vault->>Vault: validate shares
    Vault->>Core: reconstruct_secret()

    Core-->>Vault: secret

    Vault-->>CLI: hash(secret)
```

---

## System Properties

### 1. Threshold Security

- Requires ≥ `k` shares to reconstruct
- Any `< k` shares reveal **zero information**

---

### 2. Fault Tolerance

- System tolerates up to `n - k` node failures
- Reconstruction succeeds as long as threshold is met

---

### 3. Isolation

- Holders are independent
- No shared state between nodes
- No inter-holder communication

---

### 4. Ephemeral Reconstruction

- Secret exists only in Vault memory
- Immediately discarded after use
- Never logged or persisted

---

## Failure Model

Handled failures:

- Node unavailability
- Network timeouts
- Partial responses
- Duplicate or malformed shares

Not handled (v0):

- Malicious nodes
- Byzantine behavior
- Compromised threshold (`k` nodes)

---

## Deployment Model

### Local (Development)

- Multiple holders run on different ports
- Vault runs as a separate process
- CLI interacts with Vault

---

### Containerized (Docker)

- Each holder runs as a container
- Vault runs as a container
- Communication via internal network

---

## Trust Model

| Component | Trust Level                   |
| --------- | ----------------------------- |
| Holder    | Untrusted (isolated)          |
| Vault     | Semi-trusted (no persistence) |
| Core      | Trusted (pure logic)          |
| CLI       | Trusted (user-controlled)     |

---

## Design Trade-offs

### Simplicity vs Security

- No authentication (simplifies v0)
- No encryption (focus on core protocol)
- Minimal API surface

---

### Performance vs Correctness

- Sequential share fetching (simple)
- No optimization for latency
- Prioritizes correctness and clarity

---

## Future Extensions

- Parallel share fetching
- Authentication & TLS
- Secure share refresh protocol
- Persistent encrypted storage
- Byzantine fault tolerance
- Kubernetes deployment

---

## Summary

Horcrux implements a **clean separation of concerns**:

- Cryptography → `core`
- Storage → `holders`
- Coordination → `vault`
- Interface → `cli`

This modular design ensures:

- Testability
- Extensibility
- Clear security boundaries

---

**System Type:** Distributed Threshold System
**Security Model:** Information-theoretic (Shamir-based)
**Failure Model:** Crash + network faults (non-Byzantine)
