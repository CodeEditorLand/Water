# Harness::Harness::ExtHost: start the server's extension host under inspect

## Contract

- `Start(ServerPort, ExtPort, Process, InitData) -> Result<Session, String>`:
  waits for the server port, performs the raw WebSocket upgrade with
  `skipWebSocketFrames=true`, sends the `auth` / `sign` / `connectionType`
  control messages (`desiredConnectionType: 2`, `args: { language, port }`),
  reads back `{ debugPort }`, and keeps the socket alive for the run.
- `MUST` open the `ExtensionHost` connection itself: the VS Code server does not
  spawn an extension host until a client opens one with `startParams.port`, and
  `--inspect-extensions` is not a server option; the server's
  `ExtensionHostConnection.start` then forks `bootstrap-fork.js` with
  `--inspect=<debugPort>`, so Shock can resolve and attach to the extension-host
  inspector target as well as the main target.
- `Session` MUST own a small `PersistentProtocol` client loop: acknowledge
  incoming frames, answer `MainThread*` RPC requests with harmless defaults,
  send the `ExtensionHostInitData` JSON when the host sends `Ready`, send
  `$initializeConfiguration` when it sends `Initialized`, and expose `Activate`
  to send `$initializeWorkspace` once the harness has attached and armed the
  probe; `Harness::Activate` owns the message shapes.
- Refuses a server that never listens or exits first (`Server_Exited: <status>`,
  `Server_Listen_Timeout`), a failed upgrade, handshake or missing debug port
  (`ExtHost_Connect_Failed`, `ExtHost_Handshake_Failed`,
  `ExtHost_Start_Failed`), an extension host that never completes the workbench
  handshake (`ExtHost_Init_Timeout`, `ExtHost_Init_Failed`,
  `ExtHost_Activate_Failed`), a failed vsda stub rename
  (`ExtHost_Prepare_Failed: <message>`) and an unavailable port
  (`Port_Unavailable`) (mechanism: `Result`).

## Limits

- Does not validate the server's WebSocket accept header; the nonce is fixed
  because the server only hashes it.
- `Session::drop` aborts the reader task, which drops the socket; it sends no
  close frame.
- `Disable_Stub_Vsda` only renames a `vsda` directory whose `index.js` lacks
  `validator` or `signer`; it does not install or repair one.
