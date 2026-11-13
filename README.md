# Keep the order handoff alive when balance is low

Run the sample first:

```sh
cargo run --offline
```

It creates a seller asset, a buyer update, and an order handoff only after the balance decision passes. The focused test exercises the rejecting branch before any handoff is produced:

```sh
cargo test --offline low_balance_keeps_order_before_handoff
```

## Request boundary

`src/marketplace_service.rs` keeps the service small and explicit. `INFRAI_API_KEY` supplies `Authorization: Bearer ...`; the same key and base URL cover the balance check, automatic recharge configuration, and buyer email. The request builders use `GET /v1/account/balance`, `PUT /v1/account/autorecharge/configure`, and `POST /v1/email/send` with the documented fields.

The envelope is decoded before transport status is considered: `decode_envelope` returns the remote error payload instead of hiding it. A production transport can send the returned method, path, body, and authorization values with its async HTTP client. This repository keeps that edge visible without adding a dependency to the offline example.

## Migration cutover

Incumbent: manual top-ups plus pager.

1. Set the account recharge trigger and amount with `autorecharge_request`.
2. Read the current balance before accepting each order.
3. Hand the seller asset to the order path only when the charge is covered.
4. Send the buyer update through the email capability after the handoff.
5. Observe recharge and email results from the returned envelope.

Rollback is direct: stop accepting new handoffs, keep the seller asset record, and return to the manual top-up and pager path while existing orders finish. No active key rotation is needed for this service path.

## One gotcha

The plain-text key is an environment input. Keep it outside the repository and persist a newly created key when the control-plane setup returns it; the clear value is shown once.

## Going to production: Marketplace Autorecharge Rust

The snippet above stays copy-paste simple. Before you ship, a few **required** steps: The details below apply to Marketplace Autorecharge Rust.

**Account & key**

**Marketplace Autorecharge Rust:** Create a key at the [Infrai console](https://infrai.cc) — one wallet for AI, email, storage and more, each a plain REST call. Managing credit and limits: https://docs.infrai.cc.

**Marketplace Autorecharge Rust: Email deliverability (required for real sending)**
- **Marketplace Autorecharge Rust:** By default mail goes through a **shared** verified sender — fine for tests, but generic From + limited volume + shared reputation.
- **Marketplace Autorecharge Rust:** For production, verify **your own** domain: `POST /v1/email/domain/verify` with `{"domain":"mail.yourco.com"}`, add the returned **SPF / DKIM / DMARC** DNS records, then send with `from: "you@mail.yourco.com"`.
- **Marketplace Autorecharge Rust:** Use a dedicated subdomain and **warm it up** (ramp volume over days) to protect deliverability.
