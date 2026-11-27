# Session SQLite write coordination

Session records remain in one `sessions.sqlite3` file in the configured session
directory. Git worktree isolation does not create separate session databases.

Every built-in session-store mutation now goes through a dedicated writer for
the canonical database path. Session commits, summaries, projection updates,
cursor creation/acknowledgement, deletion, and schema initialization use the same
coordination boundary. Different databases have independent workers.

## Execution contract

- One dedicated worker runs accepted operations in FIFO order. Each operation
  opens the current database under the advisory lock and checks its schema,
  avoiding stale connections after a data directory is replaced or restored.
- Each database admits up to 64 queued operations plus the running operation.
  Saturation returns `SESSION_WRITE_QUEUE_FULL`; it never silently drops writes.
- Async callers await a reply without occupying a Tokio blocking worker.
- Dropping a waiter does not revoke an accepted operation. Session commits keep
  their existing revision checks and durable retry identity, so a cancelled save
  can acknowledge its earlier commit without duplicating records.
- Replies follow transaction commit. Open transactions are rolled back on an
  operation error or panic; returning success with an open transaction is rejected.
- Cooperating processes use `sessions.sqlite3.writer.lock` to serialize their
  operations. A thirty-second lock timeout returns `SESSION_WRITER_BUSY`; waits
  beyond five seconds are logged as contention. Durable commits on a slow disk
  can hold the lock for seconds each and run back to back across processes.
- Cursor polling (`consumer::next`, `consumer::start_at_tail`) checks for an
  existing cursor row with a reader and submits a write only when it is missing.
- Reads check the current database schema, queuing initialization only when an
  upgrade is needed. Current-schema reads use independent WAL connections without
  waiting for queued writes. `synchronous=FULL` remains enabled.
- All built-in connections, including schema probes and read-only provenance
  readers, suppress SQLite's last-connection-close checkpoint. Short operations
  retain their WAL instead of checkpointing and deleting it on every close.
  The normal 1,000-page automatic checkpoint is still enabled. Before a new
  write, a retained WAL at that threshold also receives a passive checkpoint:
  reopening the database can reconstruct its WAL index without remembered
  checkpoint progress, preventing page reuse otherwise. Passive checkpoints
  do not wait for readers. Writers set `journal_size_limit=0` so a safe WAL reset
  discards unused capacity; a prior large transaction must not cause every
  subsequent small write to trigger another checkpoint. SQLite preserves the
  active frames. A long-lived reader can still prevent reuse and
  allow WAL growth until its snapshot is released. This does not cache
  connections, change transaction boundaries, or reduce commit durability.
  External SQLite clients can still perform their own close-time checkpoints.
- Session snapshots still batch their dirty message/tool suffixes into one
  atomic commit. Unrelated operations are not combined into one transaction.

Use `coordinator::write` or `write_async` for new mutation entry points. Inside
the callback, use the supplied connection; recursively opening or submitting
through the coordinator is rejected as `SESSION_WRITE_REENTRANT`.

The registry retains workers until process exit. The advisory lock coordinates
updated CodeTether processes; arbitrary SQL clients and older binaries do not
participate in that lock and can still cause SQLite busy errors.

## Backup and incident handling

The retained `sessions.sqlite3-wal` can contain committed records that are not
yet in `sessions.sqlite3`, even after all processes have closed cleanly. Never
delete it as lock recovery, and do not copy the main database alone as a backup
unless a successful checkpoint has incorporated the WAL. Use SQLite's backup
API or a consistent snapshot of the database and its sidecars. Before replacing
a session directory, quiesce its writers. Neither deleting the advisory lock
nor separating Git worktrees is a fix for shared-database contention.

## Focused checks

```sh
cargo test -p codetether-session-store
cargo test -p codetether-session-store --test swarm_write_contention -- --nocapture
```