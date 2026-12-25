//! # Harness::Test::Harness::Ready::Ready_Target_Fetches_And_Filters_JSON_List: Ready_Target_Fetches_And_Filters_JSON_List
//!
//! ## Contract
//!
//! - Leaf `Ready::Ready_Target_Fetches_And_Filters_JSON_List` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Ready::Target` fetches a JSON target list and filters it to node
/// targets with URLs.
#[tokio::test]
async fn Fn() {
	let Listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

	assert_eq!(
		(loop {
			match Ready::Inspector::Target::Fn(
				&Listener.local_addr().unwrap().to_string(),
			)
			.await
			{
				Ok(URLs) => break URLs,

				Err(Error)
					if tokio::time::Instant::now()
						< (tokio::time::Instant::now()
							+ std::time::Duration::from_secs(15)) =>
				{
					let _ = Error;

					tokio::time::sleep(std::time::Duration::from_millis(25))
						.await;
				},

				Err(Error) => panic!("Ready_Target failed: {Error}"),
			}
		}),
		vec!["ws://127.0.0.1:9999/devtools/page/1".to_string()]
	);

	tokio::spawn(async move {
		loop {
			let Ok((mut Socket, _)) = Listener.accept().await else {
				break;
			};

			let Body = r#"[{"id":"1","type":"node","webSocketDebuggerUrl":"ws://127.0.0.1:9999/devtools/page/1"},{"id":"2","type":"page","webSocketDebuggerUrl":"ws://127.0.0.1:9999/devtools/page/2"}]"#;

			let Response = format!(
				"HTTP/1.1 200 OK\r\nContent-Type: \
				 application/json\r\nContent-Length: {}\r\nConnection: \
				 close\r\n\r\n{}",
				Body.len(),

				Body
			);

			let _ = async {
				let mut Buffer = [0u8; 2048];

				let _ = Socket.read(&mut Buffer).await;

				Socket.write_all(Response.as_bytes()).await?;

				Socket.shutdown().await
			}
			.await;
		}
	}).abort();

	use tokio::io::{AsyncReadExt, AsyncWriteExt};
}

use std::{
	path::{Path, PathBuf},
	process::{Command, Stdio},
};

use ::Harness::Harness::{
	self,
	Activate,
	CDP,
	Child,
	Environment,
	Events,
	ExtHost,
	Home,
	Launch,
	Live,
	Logs,
	Probe,
	Ready,
	Server,
	Supervisor,
	Synthetic,
	Validate,
};
