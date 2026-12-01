# Network transport

The layer under the netcode families in `research/core/networking.md`: how messages get between two machines, across NATs, with reliability and encryption.

## Requirements

- Message-oriented (games send discrete messages, not streams), with reliable and unreliable delivery.
- Encryption and authentication.
- Connection across NAT (most players are behind one), with a relay fallback.
- Congestion control that does not starve other traffic.
- Measurable behaviour under loss, latency and jitter.

## Protocols

- **UDP** is the substrate: no ordering, no reliability, no congestion control, no NAT awareness. Everything else is built on it.
- **QUIC** (RFC 9000, *memory* for the number): encrypted, multiplexed streams and datagrams over UDP, with congestion control and connection migration. It requires TLS 1.3 and its public-key handshake relies on certificates, which games without servers do not have. A Hacker News discussion of QUIC for games raises exactly this trade-off (**secondary**).
- **WebRTC data channels** (SCTP over DTLS over ICE; RFC 8831 and RFC 8445 for ICE, *memory*): reliable and unreliable channels with NAT traversal built in.
- **GameNetworkingSockets** (Valve; **checked** in its repository): a connection-oriented, message-oriented transport over UDP. Reliable and unreliable messages; an ack-vector reliability layer based on DCCP and Google QUIC (**checked**); AES-GCM-256 per packet with Curve25519 key exchange (**checked**); ICE through Google WebRTC for NAT traversal (**checked**); lanes for prioritised streams on one connection; a simulator for latency and loss (**checked**). The C interface makes it bindable from Rust.

## NAT traversal

Most home connections are behind a NAT. A connection tries, in order:

1. **STUN** (RFC 8489, *memory*): a peer asks a public server which address it appears to have from outside, and shares it. Works for most NAT types.
2. **ICE** (RFC 8445, *memory*): gathers candidates (local, server-reflexive from STUN, relayed from TURN), exchanges them through a signalling channel, and checks pairs until one works.
3. **TURN** (RFC 8656, *memory*): a relay that carries the traffic when no direct path exists. The relay operator pays the bandwidth.
4. **Symmetric NAT and hard cases**: hole punching fails and the relay is required.

GameNetworkingSockets' open-source version has no relay or NAT-piercing service of its own (**checked**: the repository's statement). Its Steamworks version has a relay network. An open-source deployment needs its own STUN and TURN servers and a signalling service (**checked**: the repository's P2P requirements). Factorio's developers describe NAT punching for their multiplayer too (*Friday Facts #76*, `research/core/networking.md`).

## Reliability and congestion

- **Reliability** is done with acknowledgements. An ack vector (the receiver reports which packet numbers arrived) is more precise than a cumulative acknowledgement, which is why GameNetworkingSockets and QUIC use it (**checked**).
- **Congestion control** stops the sender overwhelming the path. GameNetworkingSockets' open version currently uses a fixed, configurable rate, because bandwidth estimation was disabled during a reliability-layer rewrite (**checked**: the repository note). A game usually wants a fixed budget, not a TCP-friendly rate, since its send rate is already bounded by the simulation.

## Testing transport

- A **network simulator** with fixed seeds: latency, jitter, loss, duplication and reordering, on a loopback link in tests. GameNetworkingSockets ships one (**checked**). For our own transport, the simulator is a test dependency.
- **Fault injection** at the message layer: drop every Nth reliable message and check that the connection recovers.
- **Measurement**: round-trip time and loss per connection, reported to the Output dock.

## Plan

1. For the first multiplayer prototype, use GameNetworkingSockets through its C interface behind a Rust wrapper. Check its licence and build before adoption.
2. Own STUN and TURN servers (coturn is the usual open-source choice, *memory*) and a signalling service, when the first peer-to-peer test needs them.
3. Our own transport only if the wrapper's limits block a requirement, with the simulator and fault tests as acceptance criteria.

## What we take

1. Ack-vector reliability with unreliable channels on one connection.
2. Encryption from the first version, not added later.
3. A fixed-seed network simulator in the test suite, and fault injection for reliable messages.
4. ICE for connection setup, with a relay fallback and its bandwidth cost stated for any deployment.
