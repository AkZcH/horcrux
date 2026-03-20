# Horcrux Protocol Specification

## 1. Scope

This document specifies the **wire protocol, data formats, and semantics** for Horcrux — a distributed threshold secret vault based on Shamir’s Secret Sharing.

This protocol is intentionally minimal. It defines **only what is required** for correctness, security, and interoperability between components.

Anything not specified here is **out of scope** and must not be assumed.

---

## 2. System Roles

### 2.1 Vault (Coordinator)

* Orchestrates threshold operations
* Enforces `(k, n)` policy
* Requests shares from holders
* Performs reconstruction in-memory
* Executes protected operations

The Vault is **not trusted with long-term secret storage**.

---

### 2.2 Share Holder

* Stores exactly **one Shamir share**
* Exposes a minimal network API
* Does not know `k`, `n`, or other holders
* Does not perform reconstruction

Share Holders are **independent failure domains**.

---

## 3. Cryptographic Model

### 3.1 Finite Field Assumptions

All cryptographic operations are performed over a finite field $\mathbb{F_p}$, where:

- `p` is a **public prime modulus**
- `p` MUST satisfy `p > max(secret, n)`
- All arithmetic operations are performed modulo `p`
- Division is implemented as multiplication by a modular inverse

The choice of `p` is a **system-level parameter** and is not secret.

---

### 3.2 Secret Representation

The secret `D` is treated as an element of $\mathbb{F_p}$.
If the original secret does not fit within the field:
- It MUST be rejected, or
- It MUST be deterministically split into multiple field-sized blocks  
  (multi-block secrets are out of scope for this version of the protocol)

Implicit truncation or encoding is forbidden.

---

### 3.3 Shamir Construction

Shamir’s Secret Sharing is used exactly as defined in the original scheme:

- A random polynomial `q(x)` of degree `k−1` is constructed
- The constant term `q(0)` is equal to the secret `D`
- Shares are generated as evaluations `q(x_i)` for distinct, non-zero `x_i`

Security relies on the information-theoretic guarantee that any set of fewer than `k`
shares leaves `q(0)` completely undetermined.

---

### 3.4 Reconstruction Semantics

Lagrange interpolation is used **only to evaluate the polynomial at `x = 0`**:

- The full polynomial MUST NOT be reconstructed
- Polynomial coefficients MUST NOT be stored or exposed
- Reconstruction is transient and memory-bound

This minimizes secret exposure and implementation risk.

---

### 3.5 Implementation Assumptions

This protocol assumes:

- Correct finite-field arithmetic
- Correct modular reduction (including negative values)
- Constant-time arithmetic where applicable

Violation of these assumptions invalidates all security guarantees.

---

## 4. Epochs and Versioning

### 4.1 Epoch Definition

An **epoch** is a monotonically increasing identifier representing a single generation of shares derived from the same underlying secret.

* Each share is bound to exactly one epoch
* Epochs start at `0` or `1`
* Epoch increments on every successful share refresh

Shares from **different epochs must never be combined**.

---

## 5. Data Formats

### 5.1 Share Object (Canonical)

```json
{
  "epoch": 5,
  "x": 3,
  "y": 912381231
}
```

#### Field Semantics

* `epoch` (`u64`): Share generation identifier
* `x` (`u128`): Share index (must be non-zero and unique per epoch)
* `y` (`u128`): Polynomial evaluation value

#### Invariants

* `x != 0`
* `(x, epoch)` uniquely identifies a share
* Shares are immutable once issued

---

## 6. Holder API

The Holder exposes **exactly two endpoints**.

### 6.1 GET /share

Returns the share for a specific epoch.

#### Request

```
GET /share?epoch=<u64>
```

#### Successful Response (200 OK)

```json
{
  "epoch": 5,
  "x": 3,
  "y": 912381231
}
```

#### Failure Responses

| Status | Meaning                                        |
| ------ | ---------------------------------------------- |
| 404    | Holder does not possess a share for this epoch |
| 409    | Holder is currently mid-refresh                |
| 500    | Internal holder failure                        |

The Holder **must not** return shares for any epoch other than the one requested.

---

### 6.2 POST /refresh

Triggers a local share refresh.

#### Request

```json
{
  "epoch": 5
}
```

#### Successful Response

* `200 OK` — Share refreshed to `epoch + 1`

#### Failure Responses

| Status | Meaning                   |
| ------ | ------------------------- |
| 400    | Incorrect or stale epoch  |
| 409    | Refresh already performed |
| 500    | Internal holder failure   |

#### Security Constraint

The refresh endpoint **must never return share material**.

---

## 7. Vault Reconstruction Semantics

The Vault MUST:

1. Request shares for a single, explicit epoch
2. Validate all responses before use
3. Reject:

   * Duplicate `x` values
   * Mixed epochs
   * Malformed or out-of-range values
4. Attempt reconstruction only when ≥ `k` valid shares are collected
5. Zeroize reconstructed secrets immediately after use

The Vault MUST NOT:

* Cache shares
* Retry reconstruction across epochs
* Persist reconstructed secrets

Failures must be **fail-closed**, not best-effort.

---

## 8. Failure Model

The protocol explicitly handles:

* Holder crashes
* Network timeouts
* Partial responses
* Malformed or replayed shares

The protocol does **not** attempt to recover from:

* Compromise of ≥ `k` honest holders
* Cryptographic primitive failure

---

## 9. Serialization Rules

* JSON is used for all messages (prototype phase)
* All numeric fields are unsigned integers
* No implicit defaults are allowed
* Missing fields are invalid

Binary formats may be introduced later but are out of scope for this version.

---

## 10. Non-Goals

This protocol does **not** define:

* Authentication or identity
* Transport security (TLS)
* Consensus or leader election
* Persistent secret storage
* Multi-secret support

These concerns may be layered on later without modifying core semantics.

---

## 11. Security Posture Summary

* No single node can reconstruct the secret
* Compromise of up to `k−1` holders leaks zero information
* Replay attacks are mitigated via epochs
* Reconstruction is transient and memory-bound

Correctness depends on strict adherence to this specification.
