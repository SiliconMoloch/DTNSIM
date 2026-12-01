*This project was made to develop my Rust skills and deepen my knowledge of the DTN protocol.*

# DTNSIM

A small Delay/Disruption Tolerant Networking simulator written in Rust. It is driven by the [ESA/CCSDS reference scenarios](https://github.com/esa/ccsds-dtn-reference-scenarios/tree/release) and built around three crates: `dtnsim` (event engine, scenario parsing, UI and metrics), `bpv7` (minimal BPv7 structures: primary block and canonical blocks) and `cbor` (the CBOR encoder/decoder used by `bpv7`).



![Demo: selecting the custom scenario from the menu, then running the simulation](docs/demo.gif)

## What it does

- reads the six files of a scenario: `nodes.json`, `traffic.json`, `policy.json`, `planned_contacts.csv`, `actual_contacts.csv` and `visibility.csv`;
- creates one `BundleAgent` per node, with a storage capacity;
- schedules `ContactStart`, `ContactEnd`, `BundleGeneration`, `TransferComplete` and `BundleExpiration` events;
- creates BPv7 bundles, stores them, forwards them over active contacts and counts `generated`, `transferred`, `delivered`, `expired` and `dropped` metrics.

## Scenarios

The ESA scenarios are **not required**. The simulator only needs a directory containing the six files listed above, so you can use your own scenarios as well.

`fetch_scenarios.sh` is an optional helper: it copies the versions from the git submodule into `scenarios/` under names such as `low-earth-orbit_v1.0`.

```bash
git submodule update --init --recursive   # only if you want the ESA scenarios
./fetch_scenarios.sh
```

You can skip both commands. `scenarios/` is gitignored, so it is a convenient place to drop your own folders.

## Build and test

```bash
cargo check --workspace
cargo test --workspace
```

## Run

With no argument, the binary starts from `scenarios/` and shows an interactive menu:

```bash
cargo run -p dtnsim
```

With a path to a scenario directory, no prompt is shown:

```bash
cargo run -p dtnsim -- external/ccsds-dtn-reference-scenarios/low-earth-orbit/v1.0
```

Output from the custom scenario used in the demo ends with:

```text
Initialized 12 BundleAgents
Loaded 12 traffic definitions
Loaded 760 planned contacts
Loaded 758 actual contacts
Starting DTN simulation...
[820540800001] Bundle generated: 3 -> 0, size: 64000
[820546369835] Transfer completed: 9 -> 7, bundle 6
Simulation finished.
Generated: 12 | Transferred: 770 | Delivered: 0 | Expired: 0 | Dropped: 0
```

## Layout

| Crate | Role |
| --- | --- |
| `crates/dtnsim` | event engine, scenario parsing, interactive UI and metrics |
| `crates/bpv7` | minimal BPv7 structures: primary block, canonical blocks |
| `crates/cbor` | CBOR encoder/decoder used by `bpv7` |

Inside `dtnsim`, the code follows the execution order: `main.rs` → `ui/` → `parse/` → `simulation/engine.rs` → `simulation/event.rs`.

## Known limitations

These simplifications keep the engine readable; they should be addressed before using the simulator for any performance comparison:

- minimal routing: a bundle is forwarded on every outgoing contact, without route computation. `delivered` can therefore stay at `0`;
- BPv7 EIDs are still unset (`Eid::None`); the final destination is tracked in an internal `final_destinations` table;
- scenario TTLs are parsed but `BundleExpiration` events are not scheduled yet: `expired` stays at `0`;
- `MAX_BUNDLES_PER_TRAFFIC = 1` caps generation because the reference flows have `end_time = -1`;
- no BPSec and no fragmentation;
- contacts are keyed by `(source, destination)`, so overlapping contacts on the same pair are not distinguished.

## Next steps

- finish CBOR and BPv7 so they are RFC compliant (CBOR decoder, RFC 9171 bundle encode/decode, CRC calculation and validation, real `dtn:`/`ipn:` EIDs, block extensions and fragmentation);
- schedule `BundleExpiration` from the parsed TTLs;
- carry the destination in the BPv7 EID and remove `final_destinations`;
- identify contacts by an id rather than by pair;
- add a simple routing policy and a test scenario that actually delivers bundles;
- connect the simulator to the [udpserv](https://github.com/SiliconMoloch/udpserv) server.
