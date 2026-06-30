//! Serveur Unix socket : accept, lecture des requêtes JSON, stream des
//! `ProgressEvent` puis réponse finale.

use timbre_core::socket_path;
use timbre_core::types::{DaemonMessage, ProgressEvent, Request};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::mpsc;
use tracing::{info, warn};

use crate::dispatch;
use crate::shared::Shared;

/// Lie le socket (en supprimant un éventuel socket périmé) et boucle d'accept.
pub async fn run(shared: Shared) -> anyhow::Result<()> {
    let path = socket_path();
    let _ = std::fs::remove_file(&path);
    let listener = tokio::net::UnixListener::bind(&path)?;
    info!(?path, "daemon timbred en écoute");
    loop {
        let stream = match listener.accept().await {
            Ok((stream, _)) => stream,
            // Une erreur d'accept transitoire ne doit pas tuer le serveur.
            Err(e) => {
                warn!(error = %e, "accept échoué, on continue");
                continue;
            }
        };
        let shared = shared.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_conn(stream, shared).await {
                warn!(error = %e, "connexion close sur erreur");
            }
        });
    }
}

/// Traite une connexion : une ou plusieurs requêtes ligne par ligne.
async fn handle_conn(stream: UnixStream, shared: Shared) -> anyhow::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    while let Some(line) = lines.next_line().await? {
        if line.trim().is_empty() {
            continue;
        }
        process_request(&line, &shared, &mut writer).await?;
    }
    Ok(())
}

/// Parse, dispatche, stream la progression puis écrit la réponse finale.
async fn process_request<W>(line: &str, shared: &Shared, writer: &mut W) -> anyhow::Result<()>
where
    W: AsyncWriteExt + Unpin,
{
    let req: Request = match serde_json::from_str(line) {
        Ok(r) => r,
        Err(e) => {
            warn!(error = %e, "requête JSON invalide ignorée");
            return Ok(());
        }
    };
    let id = req.id.clone();
    let (tx, mut rx) = mpsc::unbounded_channel::<ProgressEvent>();
    let mut fut = Box::pin(dispatch::handle(&req, shared, &tx));
    let result = loop {
        tokio::select! {
            Some(ev) = rx.recv() => write_progress(writer, &id, ev).await?,
            res = &mut fut => break res,
        }
    };
    drop(fut);
    drop(tx);
    while let Some(ev) = rx.recv().await {
        write_progress(writer, &id, ev).await?;
    }
    let msg = match result {
        Ok(data) => DaemonMessage::ok(id, data),
        Err(error) => DaemonMessage::err(id, error),
    };
    write_msg(writer, &msg).await
}

async fn write_progress<W>(writer: &mut W, id: &str, event: ProgressEvent) -> anyhow::Result<()>
where
    W: AsyncWriteExt + Unpin,
{
    let msg = DaemonMessage::Progress {
        id: id.to_string(),
        event,
    };
    write_msg(writer, &msg).await
}

async fn write_msg<W>(writer: &mut W, msg: &DaemonMessage) -> anyhow::Result<()>
where
    W: AsyncWriteExt + Unpin,
{
    let mut line = serde_json::to_string(msg)?;
    line.push('\n');
    writer.write_all(line.as_bytes()).await?;
    writer.flush().await?;
    Ok(())
}
