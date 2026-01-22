# chronos-state

A high-granularity kernel service for managing system state, event auditing, and real-time file chunk caching.

Chronos-state provides the foundational kernel services necessary for robust state management, event handling, and efficiently managing large data or file chunks in a distributed or real-time environment. It acts as a kernel layer, processing system events, managing state transitions, and providing intelligent caching mechanisms.

## Table of Contents

* [[Features](#features)]
* [[Core Architecture](#core-architecture)]
* [[Modules](#modules)]
* [[Setup & Installation](#setup--installation)]

## Features

### Real-Time State Management
The system is built around managing complex system states. It utilizes kernel-level concepts to ensure atomic state changes, detailed event auditing, and resilient tracking of context across operations.

### Event Auditing and Handling
It provides advanced event capturing and filtering capabilities, allowing for detailed auditing of system activities. Dedicated event handlers enable synchronous and asynchronous response to recorded events.

### Real-Time File Chunk Caching
Chronos-state includes a dedicated mechanism for real-time file chunk caching, optimized for memory management and rapid retrieval of cached file segments, significantly reducing I/O overhead.

### Network Interoperability
Designed with network interaction in mind, the service incorporates providers and download handlers to manage external data sources and stream efficiently.

### Intelligent Scheduling and Analysis
The system incorporates specialized algorithms and coordination structures (like Kruskal's algorithms and specialized map structures) to manage state-based dependencies and perform efficient data aggregation, pathfinding, and intelligent routing decisions.

## Core Architecture

The `chronos-state` service is structured into core functional modules responsible for state processing, networking, utilities, and API interaction.

### Kernel Components
At the heart of the system are the core state management components, including:
* **State and Event Tracking:** `glean_state`, definitions provided by `event_types.rs`, and state checking modules like `fetch_intercept_state.rs`.
* **Kernel Dispatching:** The `core_dispatcher` manages the flow of events and operations across the system.
* **Node Management:** The `node` structure and related kernels manage localized system or data units.

### Data and File Services
Specific functionality is delivered through dedicated service implementations:
* **Caching System:** `chunk_cache` manages the storage and retrieval of file segments.
* **State Aggregation:** `diff_report` assists in calculating necessary state updates.
* **Permission Management:** Dedicated handlers ensure secure operation via `permission_event_handler`.

### External Interfaces
The system provides mechanisms for interaction both externally and internally:
* **Network Providers:** Modules like `venice_provider` and `vimeo_downloader` handle external communication and data streams.
* **API Endpoints:** `api_execution` and `alias_command` facilitate instruction execution and command resolution.
* **Logging and Auditing:** Robust tracking with `audit_log_entry` and log correlation tools.

## Modules

* **`core/`**: Contains the critical state machine logic, fundamental scheduling routines (`kruskals`), state persistence mechanisms (`externalized_state`), and entity management (`node`).
* **`handlers/`**: Manages inbound event processing, exemplified by `alert_handler`.
* **`network/`**: Dedicated services for external communication, managing provider interactions and file downloading (`venice_provider`, `vimeo_downloader`).
* **`utils/`**: Houses specialized mathematical, statistical, and logging utilities such as `lloyd_kmeans`, `sieve_collection`, string manipulations (`word_expansion`), and tracking tools.
* **`api/`**: Defines the methods for executing system commands and aliases, interacting with the core state structures (`api_execution`, `alias_command`).
* **`chunk_cache/`**: Handles the implementation of the real-time file chunk caching system.

## Setup & Installation

Chronos-state is a Rust project managed via Cargo.

### Prerequisites
* Rust toolchain (via `rustup`)

### Installation

1. **Clone the repository:**
   ```bash
   git clone https://github.com/thegreatmolly529/chronos-state.git
   cd chronos-state
   ```

2. **Build the project:**
   ```bash
   cargo build --release
   ```

3. **Run the executable:**
   ```bash
   ./target/release/chronos-state
   ```

## Dependencies

Dependencies are managed via `Cargo.toml`. Project dependencies, including necessary state management crates and external tools referenced by utility implementations, are automatically resolved upon compilation. Please review the `Cargo.toml` file for specific dependency definitions.