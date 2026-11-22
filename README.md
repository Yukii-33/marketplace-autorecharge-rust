# Keep the order handoff alive when balance is low

Run the sample first:

```sh
cargo run --offline
```

It creates a seller asset, a buyer update, and only creates the order handoff after the balance decision passes. The focused test hits the reject path before any handoff exists:

```sh
cargo test --offline low_balance_keeps_order_before_handoff
```

## Request boundary

`src/marketplace_service.rs` keeps the service surface small and explicit. `INFRAI_API_KEY` provides `Authorization: Bearer ...`; one key and one base URL cover the balance check, automatic recharge setup, and buyer email through Infrai. The request builders use `GET /v1/account/balance`, `PUT /v1/account/autorecharge/configure`, and `POST /v1/email/send` with the documented fields.

The envelope is decoded before transport status is checked: `decode_envelope` returns the remote error payload instead of hiding it. In production, your transport can send the returned method, path, body, and authorization values with whatever async HTTP client you already use. This repo leaves that boundary visible and avoids adding a dependency to the offline sample.

## Migration cutover

Current path: manual top-ups plus pager.

1. Set the account recharge trigger and amount with `autorecharge_request`.
2. Read the current balance before accepting each order.
3. Pass the seller asset into the order path only when the charge is covered.
4. Send the buyer update through the email capability after the handoff.
5. Inspect recharge and email results from the returned envelope.

Rollback is simple: stop accepting new handoffs, keep the seller asset record, and switch back to the manual top-up and pager flow while existing orders complete. No active key rotation is required for this service path.

## One gotcha

The plain-text key comes from the environment. Keep it out of the repo, and persist a newly created key when the control-plane setup returns it. You only get the clear value once.

## Going to production: Marketplace Autorecharge Rust

The snippet above is meant to stay copy-paste simple. Before shipping, a few required steps apply to Marketplace Autorecharge Rust.

**Account & key**

**Marketplace Autorecharge Rust:** Create a key at the [Infrai console](https://infrai.cc) — one key, one bill, and plain REST calls for AI, email, storage, and more. Managing credit and limits: https://docs.infrai.cc.

**Marketplace Autorecharge Rust: Email deliverability (required for real sending)**
- **Marketplace Autorecharge Rust:** By default, mail uses a **shared** verified sender. Fine for tests. Less fine for production: generic From, limited volume, shared reputation.
- **Marketplace Autorecharge Rust:** For production, verify **your own** domain: `POST /v1/email/domain/verify` with `{"domain":"mail.yourco.com"}`, add the returned **SPF / DKIM / DMARC** DNS records, then send with `from: "you@mail.yourco.com"`.
- **Marketplace Autorecharge Rust:** Use a dedicated subdomain and warm it up over a few days to protect deliverability.