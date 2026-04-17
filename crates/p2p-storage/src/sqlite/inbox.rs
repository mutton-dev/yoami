use tokio_rusqlite::{Connection, Error};

pub struct InboxMessage {
    pub message_id: String,
    pub from_peer_id: String,
    pub text: String,
    pub received_at: i64,
}

pub struct SqliteInbox {
    conn: Connection,
}

impl SqliteInbox {
    pub async fn new_in_memory() -> Result<Self, Error> {
        let conn = Connection::open_in_memory().await?;
        Self::init_schema(&conn).await?;
        Ok(Self { conn })
    }

    pub async fn new(path: &str) -> Result<Self, Error> {
        let conn = Connection::open(path).await?;
        Self::init_schema(&conn).await?;
        Ok(Self { conn })
    }

    async fn init_schema(conn: &Connection) -> Result<(), Error> {
        conn.call(|c| {
            c.execute_batch(
                "CREATE TABLE IF NOT EXISTS inbox (
                    message_id   TEXT PRIMARY KEY,
                    from_peer_id TEXT NOT NULL,
                    text         TEXT NOT NULL,
                    received_at  INTEGER NOT NULL
                );",
            )?;
            Ok(())
        })
        .await
    }

    pub async fn insert(
        &self,
        message_id: &str,
        from: &str,
        text: &str,
        ts: i64,
    ) -> Result<(), Error> {
        let (mid, f, t) = (message_id.to_string(), from.to_string(), text.to_string());
        self.conn
            .call(move |c| {
                c.execute(
                    "INSERT OR IGNORE INTO inbox (message_id, from_peer_id, text, received_at) \
                     VALUES (?1, ?2, ?3, ?4)",
                    rusqlite::params![mid, f, t, ts],
                )?;
                Ok(())
            })
            .await
    }

    pub async fn list_from(
        &self,
        from: Option<String>,
        since: Option<i64>,
        limit: Option<i64>,
    ) -> Result<Vec<InboxMessage>, Error> {
        self.conn
            .call(move |c| {
                let mut stmt = c.prepare(
                    "SELECT message_id, from_peer_id, text, received_at \
                     FROM inbox ORDER BY received_at DESC",
                )?;
                let all = stmt
                    .query_map([], |row| {
                        Ok(InboxMessage {
                            message_id: row.get(0)?,
                            from_peer_id: row.get(1)?,
                            text: row.get(2)?,
                            received_at: row.get(3)?,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?;

                let msgs: Vec<InboxMessage> = all
                    .into_iter()
                    .filter(|m| from.as_deref().is_none_or(|f| m.from_peer_id == f))
                    .filter(|m| since.is_none_or(|s| m.received_at >= s))
                    .take(limit.map(|l| l as usize).unwrap_or(usize::MAX))
                    .collect();
                Ok(msgs)
            })
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_sqlite_inbox_persist() {
        let inbox = SqliteInbox::new_in_memory().await.unwrap();
        inbox
            .insert("msg-001", "peer-a", "hello", 1700000000)
            .await
            .unwrap();
        let msgs = inbox.list_from(None, None, None).await.unwrap();
        assert_eq!(msgs.len(), 1);
        assert_eq!(msgs[0].message_id, "msg-001");
    }

    #[tokio::test]
    async fn test_sqlite_inbox_dedup() {
        let inbox = SqliteInbox::new_in_memory().await.unwrap();
        inbox
            .insert("msg-dup", "peer-a", "hello", 1700000000)
            .await
            .unwrap();
        inbox
            .insert("msg-dup", "peer-a", "hello again", 1700000001)
            .await
            .unwrap();
        let msgs = inbox.list_from(None, None, None).await.unwrap();
        assert_eq!(msgs.len(), 1);
    }

    #[tokio::test]
    async fn test_sqlite_inbox_filter_by_peer() {
        let inbox = SqliteInbox::new_in_memory().await.unwrap();
        inbox
            .insert("msg-001", "peer-a", "hi", 1700000000)
            .await
            .unwrap();
        inbox
            .insert("msg-002", "peer-b", "hey", 1700000001)
            .await
            .unwrap();
        let msgs = inbox
            .list_from(Some("peer-a".to_string()), None, None)
            .await
            .unwrap();
        assert_eq!(msgs.len(), 1);
        assert_eq!(msgs[0].from_peer_id, "peer-a");
    }
}
