use rusqlite::OptionalExtension;
use tokio_rusqlite::{Connection, Error};

use crate::peer::{AllowlistStatus, PeerInfo};

pub struct SqliteAllowlistStore {
    conn: Connection,
}

impl SqliteAllowlistStore {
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
                "CREATE TABLE IF NOT EXISTS peers (
                    peer_id     TEXT PRIMARY KEY,
                    name        TEXT NOT NULL,
                    addr        TEXT NOT NULL,
                    fingerprint TEXT NOT NULL,
                    status      TEXT NOT NULL DEFAULT 'approved'
                );",
            )?;
            Ok(())
        })
        .await
    }

    pub async fn add(&self, peer: &PeerInfo) -> Result<(), Error> {
        let p = peer.clone();
        self.conn
            .call(move |c| {
                let status = status_to_str(&p.status);
                c.execute(
                    "INSERT OR REPLACE INTO peers \
                     (peer_id, name, addr, fingerprint, status) VALUES (?1, ?2, ?3, ?4, ?5)",
                    rusqlite::params![p.peer_id, p.name, p.addr, p.fingerprint, status],
                )?;
                Ok(())
            })
            .await
    }

    pub async fn get(&self, peer_id: &str) -> Result<Option<PeerInfo>, Error> {
        let id = peer_id.to_string();
        self.conn
            .call(move |c| {
                let mut stmt = c.prepare(
                    "SELECT peer_id, name, addr, fingerprint, status \
                     FROM peers WHERE peer_id = ?1",
                )?;
                let result = stmt
                    .query_row(rusqlite::params![id], |row| {
                        Ok(PeerInfo {
                            peer_id: row.get(0)?,
                            name: row.get(1)?,
                            addr: row.get(2)?,
                            fingerprint: row.get(3)?,
                            status: str_to_status(&row.get::<_, String>(4)?),
                        })
                    })
                    .optional()?;
                Ok(result)
            })
            .await
    }

    pub async fn block(&self, peer_id: &str) -> Result<(), Error> {
        let id = peer_id.to_string();
        self.conn
            .call(move |c| {
                c.execute(
                    "UPDATE peers SET status = 'blocked' WHERE peer_id = ?1",
                    rusqlite::params![id],
                )?;
                Ok(())
            })
            .await
    }

    pub async fn is_allowed(&self, peer_id: &str) -> Result<bool, Error> {
        let id = peer_id.to_string();
        self.conn
            .call(move |c| {
                let count: i64 = c.query_row(
                    "SELECT COUNT(*) FROM peers WHERE peer_id = ?1 AND status = 'approved'",
                    rusqlite::params![id],
                    |r| r.get(0),
                )?;
                Ok(count > 0)
            })
            .await
    }

    pub async fn list(&self) -> Result<Vec<PeerInfo>, Error> {
        self.conn
            .call(|c| {
                let mut stmt =
                    c.prepare("SELECT peer_id, name, addr, fingerprint, status FROM peers")?;
                let peers = stmt
                    .query_map([], |row| {
                        Ok(PeerInfo {
                            peer_id: row.get(0)?,
                            name: row.get(1)?,
                            addr: row.get(2)?,
                            fingerprint: row.get(3)?,
                            status: str_to_status(&row.get::<_, String>(4)?),
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(peers)
            })
            .await
    }
}

fn status_to_str(s: &AllowlistStatus) -> &'static str {
    match s {
        AllowlistStatus::Approved => "approved",
        AllowlistStatus::Blocked => "blocked",
    }
}

fn str_to_status(s: &str) -> AllowlistStatus {
    match s {
        "blocked" => AllowlistStatus::Blocked,
        _ => AllowlistStatus::Approved,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_sqlite_allowlist_add_and_get() {
        let store = SqliteAllowlistStore::new_in_memory().await.unwrap();
        let peer = PeerInfo {
            peer_id: "peer-001".to_string(),
            name: "alice".to_string(),
            addr: "/ip4/192.168.1.10/tcp/5000".to_string(),
            fingerprint: "alpha-bravo-charlie-delta".to_string(),
            status: AllowlistStatus::Approved,
        };
        store.add(&peer).await.unwrap();
        let got = store.get("peer-001").await.unwrap().unwrap();
        assert_eq!(got.name, "alice");
    }

    #[tokio::test]
    async fn test_sqlite_allowlist_block() {
        let store = SqliteAllowlistStore::new_in_memory().await.unwrap();
        store
            .add(&PeerInfo {
                peer_id: "p1".to_string(),
                name: "bob".to_string(),
                addr: "".to_string(),
                fingerprint: "".to_string(),
                status: AllowlistStatus::Approved,
            })
            .await
            .unwrap();
        store.block("p1").await.unwrap();
        assert!(!store.is_allowed("p1").await.unwrap());
    }
}
