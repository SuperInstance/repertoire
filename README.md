# REPERTOIRE L1

The deterministic core of REPERTOIRE, the SuperInstance swarm runtime for
Jetson AGX Thor.

The architecture guide puts eight modules at L1: the playbill, the wardrobe,
the director loop, the stage manager, the props, the quorum, the exocortex,
and the MCP bridge. This workspace is those eight modules, built as one
crate each, with the parts that do not need a model server in them and the
parts that do behind traits.

**Zero runtime dependencies.** Every crate here depends only on another
crate in this workspace. The one exception is a dev-dependency: `qthe`
2.0.0, used as a differential oracle for the quorum arithmetic and by
nothing else. `tools/check_zero_deps.py` holds the law, and CI runs it.

## The crates

| Crate | The module | What it decides |
|---|---|---|
| `repertoire-playbill` | playbill | the role manifest: what it may, and what it may not |
| `repertoire-wardrobe` | wardrobe | which costume goes out when the rack is full |
| `repertoire-director-loop` | director_loop | who plays, and what is sent to the model server |
| `repertoire-stage-manager` | stage_manager | the tape: the chain rules and the rewind |
| `repertoire-props` | props | whether a scene's work verified |
| `repertoire-quorum` | quorum | whether the vote is settled |
| `repertoire-exocortex` | exocortex | whether the house plays the scene by itself |
| `repertoire-mcp-bridge` | mcp_bridge | what the director may ask for |

Two crates carry what the eight share: `repertoire-json` (a strict JSON
reader and writer, because there is no serde here) and `repertoire-digest`
(the one hash, because two modules needed the same one).

## The rules this workspace keeps

* **No runtime dependencies.** A path dependency inside the workspace, or
  nothing.
* **Errors are enums.** No error is a string, and no refusal is a panic.
* **No `unsafe`.** Every crate says `#![forbid(unsafe_code)]`.
* **Fail closed.** A broken manifest, a broken seal, a command that wrote a
  denied path: all of them stop the line.
* **Determinism or it did not happen.** Same input, same output, every run.

## What is behind a trait

Everything that needs the model server, the git repo, the sandbox, or the
GPU is a trait with a written contract and a fake:

| Trait | Crate | The runtime it stands for |
|---|---|---|
| `LoraRuntime` | wardrobe | the vLLM adapter rack |
| `InferenceRuntime`, `AutoRouter` | director_loop | the model server |
| `TapeBackend` | stage_manager | the git tape |
| `Sandbox` | props | the equipment sandbox |
| `Director` | mcp_bridge | the playbill, the wardrobe and the tape together |
| `Sealer` | exocortex | the weaver's sha256-plus-mtime seal |

## What is NOT here

The vLLM server, the model weights, the LoRAs, the HF token and the real
git tape are Casey's and are not in this lane. The guide's Phase-0
acceptance (`run-scene` green end to end) is therefore **not reached**:
there is no model server to run a scene against. Every crate here is
testable against fakes, and every test in it runs in under a second
without a GPU.

## Building and testing

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --workspace --all-targets --locked
cargo test --workspace --locked
python3 tools/check_zero_deps.py
```

## Licence

MIT.
