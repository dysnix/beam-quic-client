# beam-quic-client

Rust client and shared protocol types for Beam QUIC `sendTransaction`,
`sendTransactionFast`, `simulateTransaction` and `simulateAndSendTransaction`.

## Install From crates.io

```toml
[dependencies]
beam-quic-client = "0.3.0"
```

Enable Solana transaction helpers when you want to pass a
`VersionedTransaction` directly:

```toml
[dependencies]
beam-quic-client = { version = "0.3.0", features = ["solana-transaction"] }
```

See [beam-quic-client/README.md](beam-quic-client/README.md) for
usage examples.

The client enables QUIC keepalive with a 10-second interval so idle connections
remain usable between submissions. Keepalive sends QUIC PING frames, not Solana
transactions.

## 0.3.0 migration

- New methods `simulate_transaction_*` and `simulate_and_send_transaction_*`
  (see the client README). The wire format stays version 1: 0.2 clients keep
  working against a 0.3 server.
- `BeamQuicClientError::Beam` gained `data` and `simulation`.
- `SubmitRequestHeader`, `SubmitResponse` and `SubmitResponseError` gained the
  optional `simulation_config`, `simulation` and `data` fields.

## Providers and 0.2.0 migration

Supported providers: `Bloxroute`, `Astralane`, `Nozomi`, and `Manka`.
Use `Provider::Manka` and `RoutingMode::Fastest` for either submission method.
Manka accepts up to 1232 wire bytes per transaction. Connect to Beam with your
Beam API key; no Manka credentials are needed in the client.

The wire format uses version 1 (`beam-submit-v1`).

Manka minimum tip: **0.001 SOL (1,000,000 lamports)**.

Manka tip destinations:

```text
rfMKugRuMGjfeodunVPy4bzQBjnPsGozwjaV3QUeG2x
rfMWRbvWQJ9933LY4GaQwdmoV8qqdkbUGFXkDDxtNvE
rfMafrD8chZGcWFo3y7oxNjbgzLbGYio595jb8eJw1B
rfMqGwHkxUxyA9AKLYBfA7ZG3Hwbt64jdDHr2PUMMF5
rfMyAcoGpSuBgnCuy6akRUkcBbBNQ1SomSG2g6JRTC4
```

Include a System Program SOL transfer to one of these addresses. Regular
submission validates the tip/provider match; fast submission skips synchronous
tip validation and requires the explicit provider.
