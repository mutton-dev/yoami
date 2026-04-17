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
                    status      TEXT NOT NULL DEFAULT 'pending'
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

    pub async fn add_pending(&self, peer: &PeerInfo) -> Result<(), Error> {
        let mut p = peer.clone();
        p.status = AllowlistStatus::Pending;
        self.add(&p).await
    }

    /// Promote a pending peer to approved. Returns false if peer is not pending.
    pub async fn approve(&self, peer_id: &str) -> Result<bool, Error> {
        let id = peer_id.to_string();
        self.conn
            .call(move |c| {
                let updated = c.execute(
                    "UPDATE peers SET status = 'approved' \
                     WHERE peer_id = ?1 AND status = 'pending'",
                    rusqlite::params![id],
                )?;
                Ok(updated > 0)
            })
            .await
    }

    pub async fn is_approved(&self, peer_id: &str) -> Result<bool, Error> {
        self.is_allowed(peer_id).await
    }

    pub async fn list_pending(&self) -> Result<Vec<PeerInfo>, Error> {
        self.conn
            .call(|c| {
                let mut stmt = c.prepare(
                    "SELECT peer_id, name, addr, fingerprint, status \
                     FROM peers WHERE status = 'pending'",
                )?;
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
        AllowlistStatus::Pending => "pending",
        AllowlistStatus::Approved => "approved",
        AllowlistStatus::Blocked => "blocked",
    }
}

fn str_to_status(s: &str) -> AllowlistStatus {
    match s {
        "pending" => AllowlistStatus::Pending,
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

    #[tokio::test]
    async fn test_pending_peer_not_allowed() {
        let store = SqliteAllowlistStore::new_in_memory().await.unwrap();
        let peer = PeerInfo {
            peer_id: "pending-001".to_string(),
            name: "carol".to_string(),
            addr: "".to_string(),
            fingerprint: "".to_string(),
            status: AllowlistStatus::Approved,
        };
        store.add_pending(&peer).await.unwrap();
        assert!(!store.is_approved("pending-001").await.unwrap());
    }

    #[tokio::test]
    async fn test_approve_pending_peer() {
        let store = SqliteAllowlistStore::new_in_memory().await.unwrap();
        let peer = PeerInfo {
            peer_id: "pending-002".to_string(),
            name: "dave".to_string(),
            addr: "".to_string(),
            fingerprint: "".to_string(),
            status: AllowlistStatus::Approved,
        };
        store.add_pending(&peer).await.unwrap();
        let approved = store.approve("pending-002").await.unwrap();
        assert!(approved);
        assert!(store.is_approved("pending-002").await.unwrap());
    }

    #[tokio::test]
    async fn test_list_pending_peers() {
        let store = SqliteAllowlistStore::new_in_memory().await.unwrap();
        for i in 0..3 {
            let peer = PeerInfo {
                peer_id: format!("peer-{i}"),
                name: format!("peer-{i}"),
                addr: "".to_string(),
                fingerprint: "".to_string(),
                status: AllowlistStatus::Approved,
            };
            store.add_pending(&peer).await.unwrap();
        }
        store
            .add(&PeerInfo {
                peer_id: "approved-peer".to_string(),
                name: "approved".to_string(),
                addr: "".to_string(),
                fingerprint: "".to_string(),
                status: AllowlistStatus::Approved,
            })
            .await
            .unwrap();
        let pending = store.list_pending().await.unwrap();
        assert_eq!(pending.len(), 3);
        assert!(pending.iter().all(|p| p.status == AllowlistStatus::Pending));
    }

    #[tokio::test]
    async fn test_blocked_stays_blocked_after_approve_attempt() {
        let store = SqliteAllowlistStore::new_in_memory().await.unwrap();
        store
            .add(&PeerInfo {
                peer_id: "bad-peer".to_string(),
                name: "eve".to_string(),
                addr: "".to_string(),
                fingerprint: "".to_string(),
                status: AllowlistStatus::Blocked,
            })
            .await
            .unwrap();
        let promoted = store.approve("bad-peer").await.unwrap();
        assert!(!promoted);
        assert!(!store.is_approved("bad-peer").await.unwrap());
        let got = store.get("bad-peer").await.unwrap().unwrap();
        assert_eq!(got.status, AllowlistStatus::Blocked);
    }
}
