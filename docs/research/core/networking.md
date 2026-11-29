# Networking and multiplayer

## Three families

1. **Deterministic lockstep.** Every peer simulates the whole game; only inputs cross the network. Bandwidth is tiny, and the game speed is that of the slowest peer. Used by Factorio (Wube, *Friday Facts #76*, 2015, **checked**): the developers describe the low data volume and the cost of any nondeterminism, which shows up as a desync.
2. **Authoritative server with client-side prediction.** The server simulates; the client predicts its own movement immediately and reconciles when the server's state arrives. The Half-Life and Quake lineage.
3. **Rollback.** Peers predict remote inputs, simulate, and re-simulate when the real input arrives. GGPO, the fighting-game netcode library, is the reference implementation (Tony Cannon, *Fight the Lag! The Trick Behind GGPO's Low-latency Netcode*, Game Developer Magazine, 2012; **checked** as a reference in a published survey).

## Client prediction and reconciliation

Yahn Bernier, *Latency Compensating Methods in Client/Server In-game Protocol Design and Optimization*, Game Developers Conference 2001 (**checked**: the paper, Valve's developer wiki copy). The key statements: a client with 500 ms latency sees its own actions 500 ms late unless it predicts; prediction requires the client to run the same movement code as the server; and the server's result corrects the client when it arrives.

The loop (sketch after Bernier and Gambetta's *Client-Side Prediction and Server Reconciliation*, *memory* for the online article):

```rust
// Client side: every input gets a sequence number and is applied locally at once.
struct Pending { seq: u32, input: Input }
fn client_tick(state: &mut State, pending: &mut Vec<Pending>, seq: &mut u32, input: Input) {
    *seq += 1;
    pending.push(Pending { seq: *seq, input });
    movement_tick(state, &input);              // the same code the server runs
}
fn on_server_state(state: &mut State, pending: &mut Vec<Pending>, server: State, acked: u32) {
    pending.retain(|p| p.seq > acked);         // drop inputs the server has processed
    *state = server;
    for p in pending.iter() { movement_tick(state, &p.input); } // replay the rest
}
```

Two rules come from Bernier's paper and are the source of most multiplayer bugs: the movement code must be shared, and the replay must use the same inputs in the same order.

## Lag compensation

The server rewinds the world to the time the shooter saw when they fired, tests the hit there, then returns. Bernier (2001, **checked**) describes it as the mechanism that lets the game compensate for connection quality; the survey below classifies it as *time warp* (rollback of the world to an event time).

The Claypool and Lee taxonomy (**checked**): Mark Claypool and collaborators, *A Survey and Taxonomy of Latency Compensation Techniques for Network Computer Games*, ACM Computing Surveys 54(11s), Article 243, 2022, DOI 10.1145/3519023. It lists more than 80 papers in 11 technique types across four groups. Use it as the map before choosing.

## Snapshot interpolation

Remote objects are shown slightly in the past, interpolated between two received snapshots. Costs latency equal to the interpolation delay; avoids prediction for remote entities. Glenn Fiedler's *Networked Physics* series on Gaffer On Games covers it (*memory*, article titles to verify).

## Transport

- UDP with sequence numbers and selective reliability for state; reliable ordered channels for chat and commands.
- Packet loss and jitter are simulated in tests (a fixed-seed network model), not only observed in play.
- The Source engine's networking model is documented on the Valve Developer Community wiki (**checked**, *Source Multiplayer Networking*).

## Determinism and networking are one problem

Lockstep needs bit-exact simulation (`physics.md`, `loop-and-time.md`). Prediction needs the same movement code on both sides. Both need the state hash. A hash per tick, compared between peers, is the desync detector Factorio built (*Friday Facts #188*, **checked**: desync reports and their use).

## Where we stand

No networking exists in WeaveEngineX. The determinism rules in `loop-and-time.md` are the prerequisite, and nothing has been measured. The heart's per-tick state is the thing the hash would cover.

## What we take

1. The first multiplayer model: deterministic lockstep for the simulation, with inputs as the only network data (Factorio, checked). It is the simplest to get right if the determinism rules hold.
2. A state hash per tick and a desync report (Factorio, checked). Build this before any networking, and use it single-player for replay tests.
3. For fast-action games later: prediction and reconciliation with a shared movement function (Bernier, checked), then lag compensation per the taxonomy.
4. A fixed-seed network simulator (latency, jitter, loss) in the test suite.
