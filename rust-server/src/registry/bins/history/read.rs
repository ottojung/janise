use super::{Connection, Event, path};

pub fn read(db: &Connection) -> Result<Vec<Event>, String> {
    let mut stmt = db.prepare("SELECT original,payload,staged_at,ended_at,purged,blocked FROM deletion ORDER BY staged_at,payload")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Event {
                original: path(r.get(0)?),
                payload: path(r.get(1)?),
                staged_at: r.get(2)?,
                ended_at: r.get(3)?,
                purged: r.get(4)?,
                blocked: r.get(5)?,
                available: false,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
}
