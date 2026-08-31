# UDP Port Scanner

A UDP port scanner for TSAM Assignment 1, Question 2.

This project is written in Rust and built with Cargo. If Rust isn't installed on your machine, follow the steps below (should only take a couple of minutes).

## 1. Install Rust (skip if `cargo --version` already works)

On Linux/macOS, run:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Confirm it worked:

```sh
cargo --version
```

(On Windows, download and run the installer from https://rustup.rs instead.)

## 2. Build and run

From this directory (the one containing `Cargo.toml`):

```sh
cargo run --release -- <IP address> <low port> <high port>
```

`cargo run` compiles the project and immediately runs it. Everything after `--` is passed as
the program's arguments.

Example - scanning the TSAM server for open UDP ports in the 4000-4100 range:

```sh
cargo run --release -- 130.208.246.98 4000 4100
```

The first build compiles the project from scratch and may take a couple of seconds; the
project has no external dependencies, so no internet access is needed for that
step (only for installing Rust itself in step 1).

## 3. What to expect

The program prints the range being scanned, then lists each port it finds open
once scanning finishes, e.g.:

```
Scanning ports at 130.208.246.98 from 4000 to 4100
Finished initial probe
Listening for responses...

Total open ports: 3
Port 4081 is open.
Port 4013 is open.
Port 4044 is open.
```
