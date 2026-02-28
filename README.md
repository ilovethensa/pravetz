# PRAVETZ

A minimal **x86_64 operating system kernel written in Rust**.
Currently, it boots into a simple shell. The long-term goal is a lightweight, terminal-only operating system with networking, audio support, and user programs, designed for practical text-based tasks such as IRC chat and note-taking.

No GUI and no mouse support are planned. PRAVETZ is intended to remain fully terminal-driven.

---

## Current Features

### Core Architecture

* Global Descriptor Table (GDT)
* Interrupt Descriptor Table (IDT)
* Hardware interrupt handling

### Memory Management

* Paging
* Basic heap allocator

### Hardware Support

* PS/2 keyboard driver
* Programmable timer support

---

## Planned Features

* Networking stack
* Audio stack
* Filesystem
* Multi-core
* User-mode

---

## Requirements

* Rust (nightly toolchain)
* QEMU (or any x86_64 emulator)

---

## Build & Run

```bash
cargo run
```
