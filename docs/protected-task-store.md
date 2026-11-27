# Protected task storage

The Linux task-store service owns the authoritative session journals under
`/var/lib/codetether-tasks`, as the `codetether-tasks` system account. Agent
processes run under a **different dedicated account**, without administrator
credentials, login access, supplementary groups, or Linux capabilities.
Full-access tool mode retains workspace access; it cannot become the storage
account. Machine administrators remain trusted.

The model never receives a writable authoritative artifact path. The existing
`session_task` operations read and update the journal through a Unix socket.
Original requirements cannot be replaced, even by reusing a task ID. Status
and evidence updates append history; completion retains the original task and
all earlier events. An authorized socket caller gets the same task validation
as the agent: completion is independently reviewed by the service, rather than
trusting a client-supplied “verified” string.

## Boundary and behavior

- The listener checks kernel peer UID, `NoNewPrivs`, empty supplementary groups,
  and empty effective, permitted, ambient and bounding capability sets.
- Journal filenames derive from a hash of the original absolute journal path
  and the authenticated UID. Client input is never used as a server file path.
- The protocol has no replace, delete, truncate or import operation. Task
  additions reject duplicates; status updates require an existing task.
- The service serializes mutation and review, preventing a requirement from
  changing during completion verification.
- The reviewer uses the native independent LLM verifier in a separate process.
  Bubblewrap provides a read-only filesystem, hidden task storage and private
  temporary data. Missing confinement, missing provider credentials, timeout,
  rejection or malformed output all reject completion. The reviewer gets the
  service-configured workspace, not a path supplied by the requesting agent.
- `/etc/codetether/task-store.socket` is root-owned routing configuration.
  Once it exists, an invalid configuration or unavailable service fails closed.
  There is no environment-variable switch back to local journals.
- Existing local journals require explicit import. They are never silently
  trusted as fallback data. Subsequent local edits do not alter service history.
- Sessions without installed routing configuration retain legacy local storage.
  That mode does **not** provide protection from full-access file writes.

The first deployment supports one dedicated client account and one verification
workspace per host. Requests are limited to 1 MiB and returned history to 16 MiB;
history is never trimmed to fit. Oversized history fails explicitly. Goal events
share the journal but retain their existing runtime authorization rules; this
service independently enforces task identity and task-completion rules.

## Installation

Use reviewed binaries produced by CI: `codetether`,
`codetether-task-store-service`, and `codetether-task-review`. This change does
not automatically install a service, migrate journals, or enable routing.
The scripts require root. Do not use an existing administrator's everyday
account as the runtime account: dropping process groups cannot revoke SSH keys,
user-service access, or other credentials already owned by that account.

1. Create an isolated runtime account and stage a writable project checkout
   for it, for example `codetether-runner` and `/srv/codetether/project`.
   Its login shell must be `/usr/sbin/nologin`, with no supplementary groups.
   Keep administrator credentials out of that account and checkout. The storage
   service must have read access to the checkout for independent verification.
2. Install the reviewed main binary at root-owned `/usr/local/bin/codetether`.
   Keep the binary and every parent directory unwritable by the runtime account.
3. Run:

   ```sh
   sudo bash deploy/task-store/install.sh codetether-runner /srv/codetether/project \
     /path/to/codetether-task-store-service /path/to/codetether-task-review
   ```

4. Supply the verifier's Vault configuration in root-owned, mode `0600`
   `/etc/codetether/task-store-secrets.env` and restart the service. The native
   provider registry uses Vault first. Do not place provider secrets in the
   workspace or command arguments. The service account needs read access to the
   evidence workspace; it does not need write access.
5. Stop existing sessions. Import each retained journal, using the **new runtime
   account UID** and the **absolute path it will have in that account's checkout**:

   ```sh
   sudo -u codetether-tasks /usr/local/libexec/codetether-task-store-service \
     --import "$(id -u codetether-runner)" \
     /srv/codetether/project/.codetether-agent/sessions/SESSION.tasks.jsonl \
     < /path/to/original/SESSION.tasks.jsonl
   ```

   Import preserves exact historical bytes, rejects malformed history and
   duplicate task IDs, and refuses to overwrite an existing journal. It is an
   administrative migration, not a way for the model to create verification.
   Retain the original journal as migration evidence.
6. Enable routing with `sudo bash deploy/task-store/activate.sh`. Restart agents
   through the protected launcher from the intended workspace:

   ```sh
   cd /srv/codetether/project
   sudo /usr/local/libexec/codetether-protected codetether-runner \
     /usr/local/bin/codetether tui
   ```

The launcher sets the runtime identity, drops capabilities and supplementary
groups, and prevents gaining privileges through executable transitions.
Ordinary processes that skip it are refused by the service. The Unix listener
is accessible for connection, but only the configured, constrained UID can
perform operations. The storage directory is private (`0700`).

## Verification

Focused tests cover immutable task IDs, rejected and accepted independent
completion, persistence across reopening, safe import, unknown operations,
UID spoofing in JSON, path traversal, runtime transport, local tampering, and
service loss. Run:

```sh
cargo test -p codetether-task-store-client -p codetether-task-store-service
cargo test -p codetether-goal-core --test protected_unavailable
cargo test -p codetether-agent --bin codetether-task-review --no-run
```

After deployment, additionally verify real account separation: from the
protected runtime, attempts to overwrite, truncate, remove, or rename the
private store must fail. Verify that an ordinary unconfined process and an
unrelated UID cannot use the socket, and that a real completion succeeds only
after independent review. Stop the service and confirm existing sessions report
unavailable storage rather than reading local files. These live account,
systemd, and provider checks require an installed deployment.
