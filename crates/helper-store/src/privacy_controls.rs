//! Member privacy choices and server-departure bookkeeping.
//!
//! - Leaderboards and rank cards are opt-in: only an explicit `visible=1` row
//!   shows a member. The choice lives in its own table so config import and
//!   feature writes (which only touch `settings`) cannot set it for others.
//! - Welcome DMs can be refused. The refusal is per Discord account, not per
//!   server, and survives member departures and server purges because it is a
//!   suppression record.
//! - Starboard exclusions are tombstones: an author removed the board copy of
//!   their message, so the next star must not republish it.
//! - `guild_departures` starts the 30-day clock after the bot leaves a server.
//!   The gateway confirms the bot is really gone before `purge_guild` runs.
use super::*;

/// Server data is erased this many days after the bot leaves (privacy policy).
pub const GUILD_DEPARTURE_RETENTION_DAYS: i64 = 30;

pub(super) fn migrate(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS guild_departures (guild_id TEXT PRIMARY KEY, left_at INTEGER NOT NULL);
         CREATE INDEX IF NOT EXISTS idx_guild_departures_left ON guild_departures(left_at);
         CREATE TABLE IF NOT EXISTS leaderboard_consents (guild_id TEXT NOT NULL, user_id TEXT NOT NULL, visible INTEGER NOT NULL, updated_at INTEGER NOT NULL, PRIMARY KEY(guild_id,user_id));
         CREATE TABLE IF NOT EXISTS welcome_dm_optouts (user_id TEXT PRIMARY KEY, created_at INTEGER NOT NULL);
         CREATE TABLE IF NOT EXISTS starboard_exclusions (guild_id TEXT NOT NULL, original_message_id TEXT NOT NULL, author_id TEXT NOT NULL, created_at INTEGER NOT NULL, PRIMARY KEY(guild_id,original_message_id));",
    )?;
    // The opt-out era stored one settings key per member. Opting in now
    // covers more (economy ranking, rank cards), so no old key counts as
    // consent: everyone starts hidden. The keys are dead and are removed on
    // every start, so a later import of them has no effect either.
    conn.execute(
        "DELETE FROM settings WHERE key LIKE 'community.leaderboard.optout.%'",
        [],
    )?;
    // Stripe events were stored whole, including the customer's email, name
    // and address. Only the event id is needed (deduplication).
    conn.execute(
        "UPDATE provider_events SET payload='{}' WHERE payload<>'{}'",
        [],
    )?;
    Ok(())
}

impl Store {
    // ---- Server departures -------------------------------------------------

    /// Start the 30-day clock for a server the bot left. An older marker is
    /// kept, so a repeated event never extends the deadline.
    pub fn record_guild_departure(&self, guild_id: &str, left_at_ms: i64) -> Result<()> {
        if guild_id.trim().is_empty() {
            return Ok(());
        }
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            "INSERT INTO guild_departures(guild_id,left_at) VALUES(?1,?2) ON CONFLICT(guild_id) DO NOTHING",
            params![guild_id, left_at_ms],
        )?;
        Ok(())
    }

    /// The bot is back in the server: cancel the pending erasure.
    pub fn clear_guild_departure(&self, guild_id: &str) -> Result<bool> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        Ok(conn.execute("DELETE FROM guild_departures WHERE guild_id=?1", [guild_id])? > 0)
    }

    pub fn guild_departure(&self, guild_id: &str) -> Result<Option<i64>> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        Ok(conn
            .query_row(
                "SELECT left_at FROM guild_departures WHERE guild_id=?1",
                [guild_id],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// At READY: servers in `present` are cancelled; servers that still hold
    /// data but are absent (the bot was removed while offline, or before this
    /// bookkeeping existed) get a marker dated `now_ms`. Nothing is erased here.
    pub fn reconcile_guild_departures(&self, present: &[String], now_ms: i64) -> Result<usize> {
        let mut conn = self.conn.lock().expect("store mutex poisoned");
        let tx = conn.transaction()?;
        tx.execute_batch("CREATE TEMP TABLE IF NOT EXISTS present_guilds (guild_id TEXT PRIMARY KEY); DELETE FROM present_guilds;")?;
        for guild_id in present {
            tx.execute(
                "INSERT OR IGNORE INTO present_guilds(guild_id) VALUES(?1)",
                [guild_id],
            )?;
        }
        tx.execute(
            "DELETE FROM guild_departures WHERE guild_id IN (SELECT guild_id FROM present_guilds)",
            [],
        )?;
        let tables = guild_scoped_tables(&tx)?;
        let mut started = 0;
        for table in tables {
            if table == "guild_departures" {
                continue;
            }
            started += tx.execute(
                &format!(
                    "INSERT INTO guild_departures(guild_id,left_at) SELECT DISTINCT guild_id, ?1 FROM \"{table}\" WHERE guild_id IS NOT NULL AND guild_id<>'' AND guild_id NOT IN (SELECT guild_id FROM present_guilds) ON CONFLICT(guild_id) DO NOTHING"
                ),
                [now_ms],
            )?;
        }
        tx.execute("DELETE FROM present_guilds", [])?;
        tx.commit()?;
        Ok(started)
    }

    /// Servers whose 30-day period has passed, oldest first.
    pub fn due_guild_departures(&self, now_ms: i64, limit: u32) -> Result<Vec<String>> {
        let cutoff = now_ms - GUILD_DEPARTURE_RETENTION_DAYS * 24 * 60 * 60 * 1_000;
        let conn = self.conn.lock().expect("store mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT guild_id FROM guild_departures WHERE left_at <= ?1 ORDER BY left_at, guild_id LIMIT ?2",
        )?;
        let rows = stmt
            .query_map(params![cutoff, limit], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<String>>>()?;
        Ok(rows)
    }

    #[cfg(test)]
    pub(crate) fn credit_economy_for_test(
        &self,
        guild_id: &str,
        user_id: &str,
        balance: i64,
    ) -> Result<()> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            "INSERT INTO economy_accounts(guild_id,user_id,balance,created_at,updated_at) VALUES(?1,?2,?3,0,0)",
            params![guild_id, user_id, balance],
        )?;
        Ok(())
    }

    /// Stored body of a provider webhook (audits that nothing personal is kept).
    pub fn provider_event_payload(&self, provider: &str, event_id: &str) -> Result<Option<String>> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        Ok(conn
            .query_row(
                "SELECT payload FROM provider_events WHERE provider=?1 AND event_id=?2",
                params![provider, event_id],
                |row| row.get(0),
            )
            .optional()?)
    }

    // ---- Leaderboards and rank cards (opt-in) ------------------------------

    pub fn set_leaderboard_visibility(
        &self,
        guild_id: &str,
        user_id: &str,
        visible: bool,
        now_ms: i64,
    ) -> Result<()> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            "INSERT INTO leaderboard_consents(guild_id,user_id,visible,updated_at) VALUES(?1,?2,?3,?4)
             ON CONFLICT(guild_id,user_id) DO UPDATE SET visible=excluded.visible, updated_at=excluded.updated_at",
            params![guild_id, user_id, visible, now_ms],
        )?;
        Ok(())
    }

    /// True only when the member explicitly chose to appear.
    pub fn leaderboard_visible(&self, guild_id: &str, user_id: &str) -> Result<bool> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        let visible: Option<bool> = conn
            .query_row(
                "SELECT visible FROM leaderboard_consents WHERE guild_id=?1 AND user_id=?2",
                params![guild_id, user_id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(visible.unwrap_or(false))
    }

    /// XP ranking of members who chose to appear, best first. Hidden members
    /// are skipped in SQL, so they never push a visible member out.
    pub fn visible_top_levels(&self, guild_id: &str, limit: u32) -> Result<Vec<LevelRecord>> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT l.guild_id,l.user_id,l.xp FROM levels l
             JOIN leaderboard_consents c ON c.guild_id=l.guild_id AND c.user_id=l.user_id AND c.visible=1
             WHERE l.guild_id=?1 ORDER BY l.xp DESC,l.user_id ASC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![guild_id, i64::from(limit.min(100))], |row| {
            Ok(LevelRecord {
                guild_id: row.get(0)?,
                user_id: row.get(1)?,
                xp: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Balance ranking of members who chose to appear (departed members are
    /// left out, as in `economy_top`).
    pub fn visible_economy_top(&self, guild_id: &str, limit: u32) -> Result<Vec<(String, i64)>> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT e.user_id,e.balance FROM economy_accounts e
             JOIN leaderboard_consents c ON c.guild_id=e.guild_id AND c.user_id=e.user_id AND c.visible=1
             WHERE e.guild_id=?1 AND e.balance>0
               AND NOT EXISTS (SELECT 1 FROM member_departures d WHERE d.guild_id=e.guild_id AND d.user_id=e.user_id)
             ORDER BY e.balance DESC,e.user_id ASC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![guild_id, i64::from(limit.clamp(1, 25))], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    // ---- Welcome DMs -------------------------------------------------------

    pub fn set_welcome_dm_optout(&self, user_id: &str, opted_out: bool, now_ms: i64) -> Result<()> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        if opted_out {
            conn.execute(
                "INSERT INTO welcome_dm_optouts(user_id,created_at) VALUES(?1,?2) ON CONFLICT(user_id) DO NOTHING",
                params![user_id, now_ms],
            )?;
        } else {
            conn.execute("DELETE FROM welcome_dm_optouts WHERE user_id=?1", [user_id])?;
        }
        Ok(())
    }

    pub fn welcome_dm_opted_out(&self, user_id: &str) -> Result<bool> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        Ok(conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM welcome_dm_optouts WHERE user_id=?1)",
            [user_id],
            |row| row.get(0),
        )?)
    }

    // ---- Member-owned content ----------------------------------------------

    /// Remove the board copy of a member's own message and keep a tombstone so
    /// later stars do not republish it. Returns the board message id to delete.
    pub fn exclude_from_starboard(
        &self,
        guild_id: &str,
        original_message_id: &str,
        author_id: &str,
        now_ms: i64,
    ) -> Result<Option<String>> {
        let mut conn = self.conn.lock().expect("store mutex poisoned");
        let tx = conn.transaction()?;
        let board: Option<String> = tx
            .query_row(
                "SELECT starboard_message_id FROM starboard WHERE guild_id=?1 AND original_message_id=?2",
                params![guild_id, original_message_id],
                |row| row.get(0),
            )
            .optional()?;
        tx.execute(
            "DELETE FROM starboard WHERE guild_id=?1 AND original_message_id=?2",
            params![guild_id, original_message_id],
        )?;
        tx.execute(
            "INSERT INTO starboard_exclusions(guild_id,original_message_id,author_id,created_at) VALUES(?1,?2,?3,?4) ON CONFLICT(guild_id,original_message_id) DO NOTHING",
            params![guild_id, original_message_id, author_id, now_ms],
        )?;
        tx.commit()?;
        Ok(board)
    }

    pub fn starboard_excluded(&self, guild_id: &str, original_message_id: &str) -> Result<bool> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        Ok(conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM starboard_exclusions WHERE guild_id=?1 AND original_message_id=?2)",
            params![guild_id, original_message_id],
            |row| row.get(0),
        )?)
    }

    /// Delete a tag only when `author_id` created it.
    pub fn delete_own_tag(&self, guild_id: &str, name: &str, author_id: &str) -> Result<bool> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        Ok(conn.execute(
            "DELETE FROM tags WHERE guild_id=?1 AND name=?2 AND author_id=?3",
            params![guild_id, name, author_id],
        )? > 0)
    }

    /// Delete a suggestion and its votes only when `author_id` wrote it in
    /// this server. The caller deletes the bot's public post.
    pub fn delete_own_suggestion(&self, guild_id: &str, id: i64, author_id: &str) -> Result<bool> {
        let mut conn = self.conn.lock().expect("store mutex poisoned");
        let tx = conn.transaction()?;
        let owned: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM suggestions WHERE guild_id=?1 AND id=?2 AND author_id=?3)",
            params![guild_id, id, author_id],
            |row| row.get(0),
        )?;
        if owned {
            tx.execute("DELETE FROM suggestion_votes WHERE suggestion_id=?1", [id])?;
            tx.execute("DELETE FROM suggestions WHERE id=?1", [id])?;
        }
        tx.commit()?;
        Ok(owned)
    }
}

/// Every table with a `guild_id` column, read from the live schema.
pub(super) fn guild_scoped_tables(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT m.name FROM sqlite_master m WHERE m.type='table' AND m.name NOT LIKE 'sqlite_%'
         AND EXISTS (SELECT 1 FROM pragma_table_info(m.name) p WHERE p.name='guild_id') ORDER BY m.name",
    )?;
    let tables = stmt
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(tables)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY_MS: i64 = 24 * 60 * 60 * 1_000;

    #[test]
    fn departure_marker_keeps_the_first_date_and_is_cancelled_by_a_rejoin() {
        let store = Store::open(":memory:").unwrap();
        store.record_guild_departure("g", 1_000).unwrap();
        store.record_guild_departure("g", 9_000).unwrap();
        assert_eq!(store.guild_departure("g").unwrap(), Some(1_000));
        assert!(store.clear_guild_departure("g").unwrap());
        assert_eq!(store.guild_departure("g").unwrap(), None);
    }

    #[test]
    fn due_departures_start_exactly_after_thirty_days() {
        let store = Store::open(":memory:").unwrap();
        let left = 1_000_000;
        store.record_guild_departure("g", left).unwrap();
        let deadline = left + GUILD_DEPARTURE_RETENTION_DAYS * DAY_MS;
        assert!(
            store
                .due_guild_departures(deadline - 1, 10)
                .unwrap()
                .is_empty()
        );
        assert_eq!(store.due_guild_departures(deadline, 10).unwrap(), vec!["g"]);
    }

    #[test]
    fn ready_reconcile_starts_clocks_only_for_absent_servers_with_data() {
        let store = Store::open(":memory:").unwrap();
        store.set_setting("present", "core.language", "en").unwrap();
        store.set_setting("gone", "core.language", "en").unwrap();
        store.upsert_tag("gone2", "hi", "hello", "u1").unwrap();
        store.record_guild_departure("present", 5).unwrap();
        store.record_guild_departure("gone", 5).unwrap();
        let started = store
            .reconcile_guild_departures(&["present".to_string()], 777)
            .unwrap();
        assert_eq!(started, 1, "only gone2 is new");
        assert_eq!(store.guild_departure("present").unwrap(), None);
        assert_eq!(store.guild_departure("gone").unwrap(), Some(5));
        assert_eq!(store.guild_departure("gone2").unwrap(), Some(777));
        // Running it again changes nothing.
        assert_eq!(
            store
                .reconcile_guild_departures(&["present".to_string()], 999)
                .unwrap(),
            0
        );
    }

    #[test]
    fn purge_guild_leaves_no_row_in_any_guild_table_except_documented_ones() {
        let store = Store::open(":memory:").unwrap();
        let conn = store.conn.lock().unwrap();
        let tables = guild_scoped_tables(&conn).unwrap();
        assert!(tables.len() > 40, "{tables:?}");
        conn.execute_batch("PRAGMA foreign_keys=OFF; PRAGMA ignore_check_constraints=ON")
            .unwrap();
        // Seed one row with guild_id='g' in every guild-scoped table, filling
        // NOT NULL columns with type-appropriate placeholders.
        for table in &tables {
            let mut stmt = conn
                .prepare(&format!(
                    "SELECT name,type,\"notnull\",dflt_value,pk FROM pragma_table_info('{table}')"
                ))
                .unwrap();
            let columns = stmt
                .query_map([], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)?,
                        row.get::<_, Option<String>>(3)?,
                        row.get::<_, i64>(4)?,
                    ))
                })
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap();
            let mut names = Vec::new();
            let mut values = Vec::new();
            for (name, kind, not_null, default, pk) in columns {
                if name == "guild_id" {
                    names.push(name);
                    values.push("'g'".to_string());
                    continue;
                }
                if (not_null == 0 && pk == 0) || default.is_some() {
                    continue;
                }
                if kind.to_ascii_uppercase().contains("INT") && pk == 1 && not_null == 0 {
                    continue;
                }
                names.push(format!("\"{name}\""));
                values.push(if kind.to_ascii_uppercase().contains("INT") {
                    "7".into()
                } else {
                    format!("'{table}-{name}'")
                });
            }
            let inserted = conn
                .execute(
                    &format!(
                        "INSERT INTO \"{table}\"({}) VALUES({})",
                        names.join(","),
                        values.join(",")
                    ),
                    [],
                )
                .unwrap_or_else(|error| panic!("seed {table}: {error}"));
            assert_eq!(inserted, 1, "seed {table}");
        }
        conn.execute_batch("PRAGMA foreign_keys=ON; PRAGMA ignore_check_constraints=OFF")
            .unwrap();
        drop(conn);
        store.purge_guild("g").unwrap();
        let conn = store.conn.lock().unwrap();
        // Login sessions expire within 8 hours and are not server content.
        let kept = [
            "helper_sessions",
            "helper_session_guilds",
            "helper_oauth_states",
        ];
        let mut leftovers = Vec::new();
        for table in &tables {
            let count: i64 = conn
                .query_row(
                    &format!("SELECT COUNT(*) FROM \"{table}\" WHERE guild_id='g'"),
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            if count > 0 && !kept.contains(&table.as_str()) {
                leftovers.push(table.clone());
            }
        }
        assert!(
            leftovers.is_empty(),
            "purge_guild left rows in {leftovers:?}"
        );
    }

    #[test]
    fn leaderboard_is_hidden_until_the_member_opts_in() {
        let store = Store::open(":memory:").unwrap();
        assert!(!store.leaderboard_visible("g", "u").unwrap());
        store.set_leaderboard_visibility("g", "u", true, 1).unwrap();
        assert!(store.leaderboard_visible("g", "u").unwrap());
        assert!(!store.leaderboard_visible("other", "u").unwrap());
        store
            .set_leaderboard_visibility("g", "u", false, 2)
            .unwrap();
        assert!(!store.leaderboard_visible("g", "u").unwrap());
    }

    #[test]
    fn old_opt_out_keys_grant_nothing_and_are_removed_on_every_start() {
        let store = Store::open(":memory:").unwrap();
        for value in ["false", "true"] {
            store
                .set_setting("g", &format!("community.leaderboard.optout.{value}"), value)
                .unwrap();
        }
        store.migrate().unwrap();
        assert!(!store.leaderboard_visible("g", "false").unwrap());
        assert!(!store.leaderboard_visible("g", "true").unwrap());
        for value in ["false", "true"] {
            assert_eq!(
                store
                    .get_setting("g", &format!("community.leaderboard.optout.{value}"))
                    .unwrap(),
                None
            );
        }
    }

    #[test]
    fn rankings_select_visible_members_beyond_any_number_of_hidden_ones() {
        let store = Store::open(":memory:").unwrap();
        for index in 0..150 {
            store
                .add_xp("g", &format!("hidden-{index:03}"), 1_000 + index)
                .unwrap();
            store
                .credit_economy_for_test("g", &format!("hidden-{index:03}"), 1_000 + index)
                .unwrap();
        }
        store.add_xp("g", "shown", 5).unwrap();
        store.credit_economy_for_test("g", "shown", 5).unwrap();
        store
            .set_leaderboard_visibility("g", "shown", true, 1)
            .unwrap();
        store
            .set_leaderboard_visibility("g", "hidden-149", false, 1)
            .unwrap();
        let levels = store.visible_top_levels("g", 100).unwrap();
        assert_eq!(levels.len(), 1);
        assert_eq!(levels[0].user_id, "shown");
        assert_eq!(
            store.visible_economy_top("g", 10).unwrap(),
            vec![("shown".to_string(), 5)]
        );
        assert!(store.visible_top_levels("other", 100).unwrap().is_empty());
    }

    #[test]
    fn welcome_dm_refusal_is_per_account_and_reversible() {
        let store = Store::open(":memory:").unwrap();
        assert!(!store.welcome_dm_opted_out("u").unwrap());
        store.set_welcome_dm_optout("u", true, 1).unwrap();
        store.set_welcome_dm_optout("u", true, 2).unwrap();
        assert!(store.welcome_dm_opted_out("u").unwrap());
        // A member departure or a server purge keeps the refusal.
        store.delete_member_voluntary_data("g", "u").unwrap();
        store.purge_user("g", "u").unwrap();
        store.purge_guild("g").unwrap();
        assert!(store.welcome_dm_opted_out("u").unwrap());
        store.set_welcome_dm_optout("u", false, 3).unwrap();
        assert!(!store.welcome_dm_opted_out("u").unwrap());
    }

    #[test]
    fn starboard_exclusion_removes_the_entry_and_leaves_a_tombstone() {
        let store = Store::open(":memory:").unwrap();
        store.upsert_star_entry("g", "m1", "board1", 3).unwrap();
        assert_eq!(
            store.exclude_from_starboard("g", "m1", "u", 1).unwrap(),
            Some("board1".to_string())
        );
        assert!(store.star_entry("g", "m1").unwrap().is_none());
        assert!(store.starboard_excluded("g", "m1").unwrap());
        assert!(!store.starboard_excluded("g", "m2").unwrap());
        // Idempotent when nothing is on the board.
        assert_eq!(
            store.exclude_from_starboard("g", "m1", "u", 2).unwrap(),
            None
        );
    }

    #[test]
    fn members_delete_only_their_own_tags_and_suggestions() {
        let store = Store::open(":memory:").unwrap();
        store.upsert_tag("g", "rules", "x", "author").unwrap();
        assert!(!store.delete_own_tag("g", "rules", "someone").unwrap());
        assert!(store.delete_own_tag("g", "rules", "author").unwrap());
        assert!(store.get_tag("g", "rules").unwrap().is_none());
        let id = store.create_suggestion("g", "author", "idea").unwrap();
        assert!(!store.delete_own_suggestion("g", id, "someone").unwrap());
        assert!(!store.delete_own_suggestion("other", id, "author").unwrap());
        assert!(store.suggestion(id).unwrap().is_some());
        assert!(store.delete_own_suggestion("g", id, "author").unwrap());
        assert!(store.suggestion(id).unwrap().is_none());
    }

    #[test]
    fn stripe_payloads_are_scrubbed_on_migration() {
        let store = Store::open(":memory:").unwrap();
        store
            .record_provider_event(
                "stripe",
                "evt_1",
                r#"{"data":{"object":{"customer_details":{"email":"a@example.com"}}}}"#,
            )
            .unwrap();
        store.migrate().unwrap();
        let conn = store.conn.lock().unwrap();
        let payload: String = conn
            .query_row(
                "SELECT payload FROM provider_events WHERE event_id='evt_1'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(payload, "{}");
    }
}
