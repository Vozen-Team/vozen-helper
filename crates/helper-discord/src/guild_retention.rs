//! Erase a server's data 30 days after the bot leaves it (privacy policy).
//!
//! - `guild_delete` (a real removal, not an outage) starts the clock.
//! - `guild_create` (the bot is back) cancels it.
//! - At READY, servers the bot is in are cancelled and servers that still
//!   hold data but are absent get a clock starting now; nothing is erased then.
//! - The hourly sweep asks Discord before erasing: 403/404 means the bot is
//!   really gone, 200 means it is back (cancel), anything else waits.
use helper_store::Store;
use serenity::all::GuildId;
use tracing::{info, warn};

/// Servers handled per sweep, so one sweep never floods Discord.
const PURGE_BATCH: u32 = 20;

#[derive(Debug, PartialEq, Eq)]
enum Presence {
    Present,
    Absent,
    Unknown,
}

/// `GET /guilds/{id}/roles` only succeeds while the bot is a member; it is
/// the lightest guild read with a stable response shape.
async fn bot_presence(http: &serenity::http::Http, guild_id: GuildId) -> Presence {
    match http.get_guild_roles(guild_id).await {
        Ok(_) => Presence::Present,
        Err(serenity::Error::Http(serenity::http::HttpError::UnsuccessfulRequest(response)))
            if matches!(response.status_code.as_u16(), 403 | 404) =>
        {
            Presence::Absent
        }
        Err(_) => Presence::Unknown,
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct DepartureSweep {
    pub purged: usize,
    pub rejoined: usize,
    pub deferred: usize,
}

/// Erase servers whose 30-day period ended and that Discord confirms the bot
/// is no longer in.
pub(super) async fn purge_departed_guilds(
    http: &serenity::http::Http,
    store: &Store,
    now_ms: i64,
) -> DepartureSweep {
    let mut sweep = DepartureSweep::default();
    let due = match store.due_guild_departures(now_ms, PURGE_BATCH) {
        Ok(due) => due,
        Err(error) => {
            warn!(%error, "could not load departed servers");
            return sweep;
        }
    };
    for guild_text in due {
        let Some(guild_id) = guild_text.parse::<u64>().ok().filter(|id| *id > 0) else {
            // Not a Discord id: nothing on Discord to ask, so erase it.
            if store.purge_guild(&guild_text).is_ok() {
                sweep.purged += 1;
            }
            continue;
        };
        match bot_presence(http, GuildId::new(guild_id)).await {
            Presence::Present => {
                let _ = store.clear_guild_departure(&guild_text);
                sweep.rejoined += 1;
            }
            Presence::Absent => match store.purge_guild(&guild_text) {
                Ok(()) => {
                    info!(guild_id = %guild_text, "erased server data 30 days after the bot left");
                    sweep.purged += 1;
                }
                Err(error) => {
                    warn!(guild_id = %guild_text, %error, "could not erase departed server");
                    sweep.deferred += 1;
                }
            },
            Presence::Unknown => sweep.deferred += 1,
        }
    }
    sweep
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY_MS: i64 = 24 * 60 * 60 * 1_000;

    #[tokio::test]
    async fn sweep_erases_only_servers_discord_confirms_the_bot_left() {
        let store = Store::open(":memory:").unwrap();
        for guild in [
            "100000000000000001",
            "100000000000000002",
            "100000000000000003",
        ] {
            store.set_setting(guild, "core.language", "en").unwrap();
        }
        store
            .record_guild_departure("100000000000000001", 1)
            .unwrap();
        store
            .record_guild_departure("100000000000000002", 2)
            .unwrap();
        store
            .record_guild_departure("100000000000000003", 3)
            .unwrap();
        // Not due yet: no request may be made for it.
        store
            .set_setting("100000000000000004", "core.language", "en")
            .unwrap();
        let now = 3 + 30 * DAY_MS;
        store
            .record_guild_departure("100000000000000004", now - DAY_MS)
            .unwrap();
        let (http, server) = crate::tests::mock_discord_http(vec![
            (
                404,
                serde_json::json!({"message":"Unknown Guild","code":10004}),
            ),
            (200, serde_json::json!([])),
            (500, serde_json::json!({"message":"boom","code":0})),
        ])
        .await;
        let sweep = purge_departed_guilds(&http, &store, now).await;
        let requests = server.await.unwrap();
        assert_eq!(requests.len(), 3);
        assert!(requests[0].contains("/guilds/100000000000000001/roles"));
        assert_eq!(
            sweep,
            DepartureSweep {
                purged: 1,
                rejoined: 1,
                deferred: 1
            }
        );
        // Erased.
        assert_eq!(
            store
                .get_setting("100000000000000001", "core.language")
                .unwrap(),
            None
        );
        assert_eq!(store.guild_departure("100000000000000001").unwrap(), None);
        // Back in the server: data kept, clock cancelled.
        assert!(
            store
                .get_setting("100000000000000002", "core.language")
                .unwrap()
                .is_some()
        );
        assert_eq!(store.guild_departure("100000000000000002").unwrap(), None);
        // Discord failed: nothing erased, retried next sweep.
        assert!(
            store
                .get_setting("100000000000000003", "core.language")
                .unwrap()
                .is_some()
        );
        assert_eq!(
            store.guild_departure("100000000000000003").unwrap(),
            Some(3)
        );
        assert!(
            store
                .get_setting("100000000000000004", "core.language")
                .unwrap()
                .is_some()
        );
    }
}
