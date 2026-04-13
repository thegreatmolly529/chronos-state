# Native Sidecar VM Lifecycle And Layering Test Checklist

Source files:
- `crates/sidecar/src/vm.rs`
- `crates/sidecar/src/bootstrap.rs`

Suggested test homes:
- `crates/sidecar/tests/vm_lifecycle.rs`
- `crates/sidecar/tests/layer_management.rs`
- `crates/sidecar/tests/service.rs`

## Checklist

### VM creation or teardown

- [ ] Add tests that VM creation from empty rootfs descriptors, imported snapshots, or layered rootfs descriptors succeeds only when the descriptor combination is valid.
- [ ] Add tests that VM creation failure at each stage rolls back partially created rootfs, shadow-root, mounts, or state entries.
- [ ] Add tests that VM disposal tears down running processes, listeners, sockets, callbacks, or temporary dirs without leaks and orphaned state, even when cleanup happens after partial startup failure.
- [ ] Add tests that repeated create-destroy-create cycles do reuse stale filesystem and mount state.

### Rootfs and overlays

- [ ] Add tests that root filesystem descriptors or imported snapshots follow one documented precedence rule for overlapping paths, metadata, and mount state.
- [ ] Add tests that writable upper layers seal correctly when a snapshot is exported or later re-imported.
- [ ] Add tests that bootstrap directories or shadow-root scaffolding are recreated faithfully after VM restore.
- [ ] Add tests that snapshot import/export preserves device nodes, symlinks, metadata, and mount bookkeeping needed for later reconciliation.

### Mount reconciliation

- [ ] Add tests that module-access mounts or user-declared mounts follow one documented precedence rule when they target overlapping paths.
- [ ] Add tests that command-path refresh happens after mount changes and never advertises commands from removed mounts.
- [ ] Add tests that restored mount bookkeeping is replayed before reconciliation-sensitive guest operations such as path resolution or command discovery run.
- [ ] Add tests that mount reconciliation remains stable when a VM is restored with existing active mounts or new user-declared mounts are added afterward.
