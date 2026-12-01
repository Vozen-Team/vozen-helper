//! One constructor for plain bot text that may carry user-controlled parts
//! (channel and event names, matched words, configured templates).
//!
//! `ChannelId::say` sends no `allowed_mentions`, so Discord parses every
//! mention in the text: anyone who can rename a channel or an event, or write
//! a template, could make the bot ping `@everyone`, `@here` or a role. Bot text
//! goes through `text_message`, which lets single members be mentioned (audit
//! and alert lines name them) and never mass or role mentions.
use serenity::all::{CreateAllowedMentions, CreateMessage, EditMessage};

/// Members may be pinged; `@everyone`, `@here` and roles never are.
pub(super) fn user_mentions_only() -> CreateAllowedMentions {
    CreateAllowedMentions::new()
        .everyone(false)
        .all_roles(false)
        .all_users(true)
        .replied_user(false)
}

pub(super) fn text_message(content: impl Into<String>) -> CreateMessage {
    CreateMessage::new()
        .content(content)
        .allowed_mentions(user_mentions_only())
}

pub(super) fn text_edit(content: impl Into<String>) -> EditMessage {
    EditMessage::new()
        .content(content)
        .allowed_mentions(user_mentions_only())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_no_mass_or_role_mentions(payload: &serde_json::Value) {
        let parse = payload["allowed_mentions"]["parse"]
            .as_array()
            .expect("allowed_mentions.parse is always sent");
        assert!(!parse.contains(&serde_json::json!("everyone")), "{payload}");
        assert!(!parse.contains(&serde_json::json!("roles")), "{payload}");
        assert!(
            payload["allowed_mentions"]
                .get("roles")
                .is_none_or(|roles| roles == &serde_json::json!([])),
            "{payload}"
        );
    }

    #[test]
    fn text_messages_never_ping_everyone_here_or_roles() {
        let payload = serde_json::to_value(text_message(
            "Audit: voice moved from @everyone to <@&42> by <@7>",
        ))
        .unwrap();
        assert_eq!(
            payload["content"],
            "Audit: voice moved from @everyone to <@&42> by <@7>"
        );
        assert_no_mass_or_role_mentions(&payload);
        assert_eq!(
            payload["allowed_mentions"]["parse"],
            serde_json::json!(["users"])
        );
        let edit = serde_json::to_value(text_edit("@here prices")).unwrap();
        assert_no_mass_or_role_mentions(&edit);
    }

    /// Ratchet: plain `say` sends parse every mention. Use `text_message`.
    #[test]
    fn no_source_file_sends_text_through_say() {
        let needle = [".", "say("].concat();
        for (name, source) in [
            ("lib.rs", include_str!("lib.rs")),
            ("guild_delivery.rs", include_str!("guild_delivery.rs")),
            ("economy_shop.rs", include_str!("economy_shop.rs")),
            ("shop_notice.rs", include_str!("shop_notice.rs")),
            ("temp_channels.rs", include_str!("temp_channels.rs")),
            ("manual_moderation.rs", include_str!("manual_moderation.rs")),
            ("member_privacy.rs", include_str!("member_privacy.rs")),
            ("content_reports.rs", include_str!("content_reports.rs")),
            ("guild_retention.rs", include_str!("guild_retention.rs")),
        ] {
            assert!(
                !source.contains(&needle),
                "{name} sends text with `say`; use safe_send::text_message"
            );
        }
    }
}
