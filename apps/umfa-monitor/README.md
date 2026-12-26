# Umfa Monitor

What the computer is doing: every processor core, memory and swap, network, disk
and graphics over the last minute, the apps that are running, and a way to end one
that will not close. A graphics chip shows how busy it is where it says (AMD,
NVIDIA with `nvidia-smi`, newer Intel); older Intel chips show clock speed only.

- `core/` — Rust. Reads `/proc` and `/sys`, groups each program with its own
  helpers, and ends an app only after finding it again. Parts of the system and
  other people's processes are never ended. `cargo test -p umfa-monitor-core`
- `gui/` — QML, with a small Rust object (cxx-qt) behind it.
- `./preview.sh [light|dark] [--sample]` — build and open it on this PC.

In the ISO build, but not tried in Plasma.
