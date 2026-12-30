# Architecture

```mermaid
flowchart TD
  A[Android Activity and controls] <--> B[JNI command bridge]
  B <--> C[Rust screens and material definitions]
  B <--> D[Rust discovery and transfers]
  E[WorkManager] --> B
  C <--> F[(Account SQLite database)]
  D <--> F
  D <--> G[Rust Drive v3 client]
  G <-->|HTTPS| H[Google Drive]
  D <-->|File descriptors and device state| I[SAF and MediaStore]
  D <-->|Encrypt session URL| J[Android Keystore]
  K[Google AuthorizationClient] -->|In-memory access token| B
```

### Boundaries

- **src/lib.rs** decodes commands on the calling background thread, creates a per-account SQLite connection and maps errors to fixed English messages. The account filename is derived from the Drive permission ID. The hash avoids interpolating a user identifier into a filename. It is not encryption.
- **src/ui.rs**, **src/material.rs** and **src/glass.agsl** define screen structure, commands, settings, disk queries, visual parameters and glass shading. Android binds these descriptions to views, native lists, accessibility semantics, device-scale text, drawing and animation primitives. UI stack and selection are transient in Main. Activity recreation preserves only basic navigation state.
- **src/queue.rs** applies metadata filters, source rules, date routing, content checks, policy gates, retry logic and transfer verification. **src/schema.sql** initializes schema version 1 in a transaction. WAL and busy timeouts allow UI queries during work. Future versions must migrate by user_version.
- **src/drive.rs** handles Drive requests with ureq and rustls. Redirects are disabled. Tokens are scoped to an operation. Visibility changes have separate commands. Folder lookup requires app properties, name and parent. The root alias is checked with a parent-scoped list. Folder IDs assigned before a failed create are persisted for recovery.
- **Bridge.java** binds Android file descriptors, MediaStore dates, preferences, device conditions and AES-GCM session storage. Rust takes ownership of a detached read descriptor once and closes it via File. **SyncWorker.java** serializes workers within the app's single process, requests silent authorization and posts notifications. **Main.java** handles system intents, consent and command routing. **CloudView.java** renders Rust screens with Android HWUI.

### Transfer lifecycle

```mermaid
flowchart TD
 A[Manual selection or selected tree reconciliation] --> B{New or changed?}
 B -->|Baseline or unchanged| C[Record or skip]
 B -->|Eligible| D[Persist date, category and file metadata]
 D --> E{Stable and policy permits?}
 E -->|Wait| F[Keep queue record]
 F --> E
 E -->|Yes| G[Stream SHA-256]
 G --> H{Already verified locally?}
 H -->|Yes| I[Skip unless Upload again]
 H -->|No| J[Resolve managed folders and reserve file ID]
 J --> K[Create session or query confirmed offset]
 K --> L[Send next bounded chunk]
 L -->|308| L
 L -->|Disconnected| M[Backoff and reconcile reserved ID]
 M --> K
 L -->|Success| N[Check Drive metadata and SHA-256]
 N --> O[Save link and completion]
```

WorkManager runs a one-time job on request and an optional periodic reconciliation. A visible activity also registers content observers. SAF has no uniform recursive change log, so selected directories are enumerated in batches of 96. Only changed metadata triggers capture-date queries. Files with no reported size or incomplete names are skipped. The first eligible record waits at least five seconds. Providers that change content without changing metadata can defeat this heuristic.

The engine serializes transfers to minimize resource contention. It checks the policy before reading, during hashing and between upload chunks. Cancellation does not interrupt an HTTP request already in progress. A successful remote write can still exist if the user cancels at the final boundary. No compensating delete is performed.

One worker handles at most 64 jobs and checks the elapsed budget between jobs. A large job can run until Android stops it. The next worker rehashes, retrieves metadata for the reserved ID and probes the session with a zero-byte request. A 308 response supplies the confirmed range. Expired sessions start over with the same file ID. A checksum or parent mismatch blocks completion. Rate-limit retries use exponential delays, small jitter and Retry-After. Unknown errors and exhausted retries require intervention.

See Google's [resumable upload protocol](https://developers.google.com/workspace/drive/api/guides/manage-uploads), [pre-generated file IDs](https://developers.google.com/workspace/drive/api/guides/create-file), [file metadata](https://developers.google.com/workspace/drive/api/reference/rest/v3/files) and [WorkManager scheduling](https://developer.android.com/develop/background-work/background-tasks/persistent/getting-started/define-work).
