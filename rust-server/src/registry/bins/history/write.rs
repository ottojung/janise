use super::{Connection, Event, RETENTION, bytes, params};

pub fn record(db: &Connection, event: &Event) -> Result<(), String> {
    let sql = "INSERT INTO deletion VALUES (?1,?2,?3,?4,?5)
        ON CONFLICT(payload) DO UPDATE SET ended_at=excluded.ended_at,purged=excluded.purged
        WHERE deletion.ended_at IS NULL AND excluded.ended_at IS NOT NULL";
    db.execute(
        sql,
        params![
            bytes(&event.payload),
            bytes(&event.original),
            event.staged_at,
            event.ended_at,
            event.purged
        ],
    )
    .map(drop)
    .map_err(|e| e.to_string())
}

pub fn rotate(db: &Connection, now: i64) -> Result<(), String> {
    db.execute(
        "DELETE FROM deletion WHERE ended_at < ?1",
        [now - RETENTION],
    )
    .map(drop)
    .map_err(|e| e.to_string())
}
