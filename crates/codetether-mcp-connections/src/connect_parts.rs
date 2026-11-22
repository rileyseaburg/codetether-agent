//! Open an authorized connection without losing argument boundaries.
use super::{Connection, ConnectionClient, Connections};

impl<C: ConnectionClient> Connections<C> {
    pub(crate) async fn connect_parts(
        &self,
        name: &str,
        command: &str,
        args: &[&str],
    ) -> anyhow::Result<usize> {
        let client = C::connect_subprocess(command, args).await?;
        let tool_count = client.tools().await.len();
        let command = std::iter::once(command)
            .chain(args.iter().copied())
            .collect::<Vec<_>>()
            .join(" ");
        let mut connections = self.connections.write().await;
        if let Some(existing) = connections.iter_mut().find(|conn| conn.name == name) {
            existing.command = command;
            existing.client = client;
        } else {
            connections.push(Connection {
                name: name.to_owned(),
                command,
                client,
            });
        }
        Ok(tool_count)
    }
}
