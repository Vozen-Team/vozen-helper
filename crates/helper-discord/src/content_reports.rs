//! "Report to Vozen": notice-and-action for content the bot hosts or reposts
//! (EU Digital Services Act, art. 16).
//!
//! A message context menu opens a form asking why the content is illegal.
//! The report (reporter, server, channel, message, author, a snapshot of the
//! text and attachment links, the reason) is posted to the operator's Discord
//! webhook from `HELPER_REPORT_WEBHOOK_URL`, and the reporter gets a
//! reference only after Discord accepted it. The Helper stores nothing.
//!
//! - Without the variable, the menu says reporting is unavailable.
//! - A reporter may send 5 reports per hour; all reporters together 60 per
//!   10 minutes, so the operator channel cannot be flooded.
//! - The operator usually cannot open links into other servers, so the
//!   report carries the ids and whether the message is the Helper's own post.
use super::*;
use serenity::all::{
    ActionRowComponent, CommandType, CreateInputText, CreateModal, InputTextStyle,
    InteractionContext, ModalInteraction, ResolvedTarget,
};
use std::collections::VecDeque;

pub(super) const REPORT_MENU: &str = "Report to Vozen";
pub(super) const MODAL_PREFIX: &str = "report:";
const REASON_ID: &str = "reason";
const WEBHOOK_ENV: &str = "HELPER_REPORT_WEBHOOK_URL";
const SNAPSHOT_TTL: Duration = Duration::from_secs(30 * 60);

fn pt(locale: &str) -> bool {
    locale.eq_ignore_ascii_case("pt-BR") || locale.eq_ignore_ascii_case("pt")
}

fn pick(locale: &str, en: &'static str, pt_text: &'static str) -> &'static str {
    if pt(locale) { pt_text } else { en }
}

// ---- Texts -------------------------------------------------------------------

fn unavailable_text(locale: &str) -> &'static str {
    pick(
        locale,
        "Reporting to Vozen is not available right now. Please tell this server's moderators, or contact Vozen through vozen.org.",
        "De momento não é possível denunciar ao Vozen. Fala com os moderadores deste servidor ou contacta o Vozen através de vozen.org.",
    )
}

fn server_only_text(locale: &str) -> &'static str {
    pick(
        locale,
        "Reports can only be sent from a server.",
        "As denúncias só podem ser enviadas a partir de um servidor.",
    )
}

fn cooldown_text(locale: &str) -> &'static str {
    pick(
        locale,
        "You have sent several reports recently. Please wait a while before sending another one.",
        "Enviaste várias denúncias há pouco tempo. Espera um pouco antes de enviares outra.",
    )
}

fn failed_text(locale: &str) -> &'static str {
    pick(
        locale,
        "Your report could not be delivered, so nothing was sent. Please try again in a few minutes.",
        "Não foi possível entregar a tua denúncia, por isso não foi enviada. Tenta outra vez daqui a alguns minutos.",
    )
}

fn received_text(locale: &str, reference: &str) -> String {
    if pt(locale) {
        format!(
            "Denúncia {reference} recebida. A equipa do Vozen Helper vai analisá-la segundo os seus termos e o Regulamento dos Serviços Digitais da UE e pode contactar-te pelo Discord. Obrigado. Denúncias abusivas ou falsas de propósito podem levar a restrições."
        )
    } else {
        format!(
            "Report {reference} received. The Vozen Helper team will review it under its terms and the EU Digital Services Act, and may contact you on Discord about it. Thank you. Abusive or knowingly false reports may lead to restrictions."
        )
    }
}

fn modal_title(locale: &str) -> &'static str {
    pick(locale, "Report to Vozen", "Denunciar ao Vozen")
}

fn reason_label(locale: &str) -> &'static str {
    pick(
        locale,
        "Why is this content illegal or abusive?",
        "Porque é que isto é ilegal ou abusivo?",
    )
}

fn reason_placeholder(locale: &str) -> &'static str {
    pick(
        locale,
        "Explain the problem (and the law or right, if you know it). You confirm this is true.",
        "Explica o problema (e a lei ou direito, se souberes). Confirmas que é verdade.",
    )
}

// ---- Command -----------------------------------------------------------------

pub(super) fn report_menu_command() -> CreateCommand {
    CreateCommand::new(REPORT_MENU)
        .kind(CommandType::Message)
        .contexts(vec![InteractionContext::Guild])
}

#[derive(Clone, Debug)]
struct Snapshot {
    author_id: u64,
    author_name: String,
    helper_post: bool,
    content: String,
    attachments: Vec<String>,
}

/// Message snapshots taken when the form opens, keyed by (reporter, message).
type SnapshotMap = HashMap<(u64, u64), (Instant, Snapshot)>;
/// Report times per reporter, and for everyone.
type ReportLog = (HashMap<u64, VecDeque<Instant>>, VecDeque<Instant>);

fn snapshots() -> &'static Mutex<SnapshotMap> {
    static SNAPSHOTS: std::sync::OnceLock<Mutex<SnapshotMap>> = std::sync::OnceLock::new();
    SNAPSHOTS.get_or_init(Default::default)
}

fn snapshot_of(message: &serenity::all::Message, application_id: u64) -> Snapshot {
    Snapshot {
        author_id: message.author.id.get(),
        author_name: message.author.name.clone(),
        helper_post: message.author.id.get() == application_id,
        content: message.content.chars().take(1_500).collect(),
        attachments: message
            .attachments
            .iter()
            .take(5)
            .map(|attachment| attachment.url.clone())
            .collect(),
    }
}

/// The operator webhook, only when it is a Discord webhook URL.
fn webhook_url(raw: Option<String>) -> Option<String> {
    let url = raw?.trim().to_owned();
    [
        "https://discord.com/api/webhooks/",
        "https://discordapp.com/api/webhooks/",
        "https://canary.discord.com/api/webhooks/",
        "https://ptb.discord.com/api/webhooks/",
    ]
    .iter()
    .any(|prefix| url.starts_with(prefix) && url.len() > prefix.len() + 10)
    .then_some(url)
}

fn configured_webhook() -> Option<String> {
    webhook_url(std::env::var(WEBHOOK_ENV).ok())
}

/// Called before the usual defer: a form must be the first response.
pub(super) async fn open(ctx: &Context, command: &CommandInteraction) {
    let locale = command.locale.as_str();
    let early = |text: &str| {
        CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new()
                .ephemeral(true)
                .content(text)
                .allowed_mentions(CreateAllowedMentions::new()),
        )
    };
    let target = match command.data.target() {
        Some(ResolvedTarget::Message(message)) => Some(message),
        _ => None,
    };
    let response = match (command.guild_id, target, configured_webhook()) {
        (None, _, _) | (_, None, _) => early(server_only_text(locale)),
        (_, _, None) => {
            warn!("{WEBHOOK_ENV} is not set; content reports are unavailable");
            early(unavailable_text(locale))
        }
        (Some(guild_id), Some(message), Some(_)) => {
            if let Ok(mut map) = snapshots().lock() {
                map.retain(|_, (at, _)| at.elapsed() < SNAPSHOT_TTL);
                if map.len() < 10_000 {
                    map.insert(
                        (command.user.id.get(), message.id.get()),
                        (
                            Instant::now(),
                            snapshot_of(message, command.application_id.get()),
                        ),
                    );
                }
            }
            CreateInteractionResponse::Modal(
                CreateModal::new(
                    format!(
                        "{MODAL_PREFIX}{}:{}:{}",
                        guild_id, message.channel_id, message.id
                    ),
                    modal_title(locale),
                )
                .components(vec![CreateActionRow::InputText(
                    CreateInputText::new(
                        InputTextStyle::Paragraph,
                        reason_label(locale),
                        REASON_ID,
                    )
                    .placeholder(reason_placeholder(locale))
                    .min_length(10)
                    .max_length(1_000)
                    .required(true),
                )]),
            )
        }
    };
    if let Err(error) = command.create_response(ctx, response).await {
        warn!(%error, "could not open the report form");
    }
}

fn parse_modal_id(custom_id: &str) -> Option<(u64, u64, u64)> {
    let mut parts = custom_id.strip_prefix(MODAL_PREFIX)?.split(':');
    let mut next = || parts.next()?.parse::<u64>().ok().filter(|id| *id > 0);
    let ids = (next()?, next()?, next()?);
    parts.next().is_none().then_some(ids)
}

/// Per-reporter and global budgets; true when the report may be sent.
fn within_budget(
    log: &mut HashMap<u64, VecDeque<Instant>>,
    global: &mut VecDeque<Instant>,
    user: u64,
    now: Instant,
) -> bool {
    const PER_USER: usize = 5;
    const PER_USER_WINDOW: Duration = Duration::from_secs(60 * 60);
    const GLOBAL: usize = 60;
    const GLOBAL_WINDOW: Duration = Duration::from_secs(10 * 60);
    while global
        .front()
        .is_some_and(|at| now.saturating_duration_since(*at) >= GLOBAL_WINDOW)
    {
        global.pop_front();
    }
    log.retain(|_, times| {
        times.retain(|at| now.saturating_duration_since(*at) < PER_USER_WINDOW);
        !times.is_empty()
    });
    let mine = log.entry(user).or_default();
    if mine.len() >= PER_USER || global.len() >= GLOBAL {
        return false;
    }
    mine.push_back(now);
    global.push_back(now);
    true
}

fn budget_allows(user: u64) -> bool {
    static LOG: std::sync::OnceLock<Mutex<ReportLog>> = std::sync::OnceLock::new();
    let Ok(mut state) = LOG.get_or_init(Default::default).lock() else {
        return false;
    };
    let (log, global) = &mut *state;
    within_budget(log, global, user, Instant::now())
}

fn field(name: &str, value: impl Into<String>, inline: bool) -> serde_json::Value {
    let value: String = value.into();
    let value = if value.trim().is_empty() {
        "-".to_owned()
    } else {
        value.chars().take(1_024).collect()
    };
    serde_json::json!({"name": name, "value": value, "inline": inline})
}

#[allow(clippy::too_many_arguments)]
fn report_payload(
    reference: &str,
    reporter_id: u64,
    reporter_name: &str,
    guild_id: u64,
    channel_id: u64,
    message_id: u64,
    snapshot: Option<&Snapshot>,
    reason: &str,
    at: DateTime<Utc>,
) -> serde_json::Value {
    let author = snapshot.map_or_else(
        || "unknown (message not available)".to_owned(),
        |s| {
            format!(
                "{} ({}){}",
                s.author_id,
                s.author_name,
                if s.helper_post {
                    " - Vozen Helper's own post"
                } else {
                    ""
                }
            )
        },
    );
    let quoted = snapshot.map_or_else(
        || "(The message could not be read; only its ids are known.)".to_owned(),
        |s| {
            if s.content.trim().is_empty() {
                "(no text)".to_owned()
            } else {
                s.content
                    .lines()
                    .map(|line| format!("> {line}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        },
    );
    let attachments = snapshot
        .map(|s| s.attachments.join("\n"))
        .unwrap_or_default();
    serde_json::json!({
        "username": "Vozen Helper reports",
        "allowed_mentions": {"parse": []},
        "embeds": [{
            "title": format!("Content report {reference}"),
            "description": quoted.chars().take(3_000).collect::<String>(),
            "color": 0x00E7_4C3C,
            "timestamp": at.to_rfc3339(),
            "fields": [
                field("Reporter", format!("{reporter_id} ({reporter_name})"), true),
                field("Server", guild_id.to_string(), true),
                field("Channel", channel_id.to_string(), true),
                field("Message", format!("{message_id}\nhttps://discord.com/channels/{guild_id}/{channel_id}/{message_id}"), false),
                field("Author", author, false),
                field("Reason given", reason.trim(), false),
                field("Attachments", attachments, false),
            ],
        }]
    })
}

fn reference() -> String {
    format!("R-{:08X}", rand::random::<u32>())
}

fn reason_from(modal: &ModalInteraction) -> String {
    modal
        .data
        .components
        .iter()
        .flat_map(|row| row.components.iter())
        .find_map(|component| match component {
            ActionRowComponent::InputText(input) if input.custom_id == REASON_ID => {
                input.value.clone()
            }
            _ => None,
        })
        .unwrap_or_default()
}

async fn deliver(url: &str, payload: &serde_json::Value) -> Result<()> {
    let client = HttpClient::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let separator = if url.contains('?') { '&' } else { '?' };
    let response = client
        .post(format!("{url}{separator}wait=true"))
        .json(payload)
        .send()
        .await?;
    if !response.status().is_success() {
        anyhow::bail!("report webhook answered {}", response.status());
    }
    Ok(())
}

/// The form was sent: forward it and acknowledge only after delivery.
pub(super) async fn submit(ctx: &Context, modal: &ModalInteraction) {
    if let Err(error) = modal.defer_ephemeral(ctx).await {
        warn!(%error, "report acknowledgement failed");
        return;
    }
    let locale = modal.locale.as_str();
    let text = match (parse_modal_id(&modal.data.custom_id), configured_webhook()) {
        (None, _) => server_only_text(locale).to_owned(),
        (_, None) => unavailable_text(locale).to_owned(),
        (Some(_), Some(_)) if !budget_allows(modal.user.id.get()) => {
            cooldown_text(locale).to_owned()
        }
        (Some((guild_id, channel_id, message_id)), Some(url)) => {
            let reporter = modal.user.id.get();
            let mut snapshot = snapshots()
                .lock()
                .ok()
                .and_then(|mut map| map.remove(&(reporter, message_id)))
                .map(|(_, snapshot)| snapshot);
            if snapshot.is_none()
                && let Ok(message) = ctx
                    .http
                    .get_message(ChannelId::new(channel_id), MessageId::new(message_id))
                    .await
            {
                snapshot = Some(snapshot_of(&message, modal.application_id.get()));
            }
            let reference = reference();
            let payload = report_payload(
                &reference,
                reporter,
                &modal.user.name,
                guild_id,
                channel_id,
                message_id,
                snapshot.as_ref(),
                &reason_from(modal),
                Utc::now(),
            );
            match deliver(&url, &payload).await {
                Ok(()) => {
                    info!(%reference, guild_id, channel_id, message_id, reporter, "content report forwarded");
                    received_text(locale, &reference)
                }
                Err(error) => {
                    warn!(%error, guild_id, "content report delivery failed");
                    failed_text(locale).to_owned()
                }
            }
        }
    };
    let _ = modal
        .edit_response(
            ctx,
            EditInteractionResponse::new()
                .content(text)
                .allowed_mentions(CreateAllowedMentions::new()),
        )
        .await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_discord_webhook_urls_are_accepted() {
        assert!(
            webhook_url(Some(
                "https://discord.com/api/webhooks/1/abcdefghijk".into()
            ))
            .is_some()
        );
        assert!(
            webhook_url(Some(
                " https://ptb.discord.com/api/webhooks/1/abcdefghijk ".into()
            ))
            .is_some()
        );
        assert!(
            webhook_url(Some("http://discord.com/api/webhooks/1/abcdefghijk".into())).is_none()
        );
        assert!(
            webhook_url(Some(
                "https://example.com/api/webhooks/1/abcdefghijk".into()
            ))
            .is_none()
        );
        assert!(webhook_url(Some("https://discord.com/api/webhooks/".into())).is_none());
        assert!(webhook_url(None).is_none());
    }

    #[test]
    fn modal_ids_carry_exactly_three_discord_ids() {
        assert_eq!(parse_modal_id("report:1:2:3"), Some((1, 2, 3)));
        assert_eq!(parse_modal_id("report:1:2"), None);
        assert_eq!(parse_modal_id("report:1:2:3:4"), None);
        assert_eq!(parse_modal_id("report:1:0:3"), None);
        assert_eq!(parse_modal_id("giveaway:join:3"), None);
        let longest = format!("{MODAL_PREFIX}{}:{}:{}", u64::MAX, u64::MAX, u64::MAX);
        assert!(longest.len() <= 100, "Discord caps custom ids at 100");
    }

    #[test]
    fn payload_carries_ids_reason_and_snapshot_and_never_pings() {
        let snapshot = Snapshot {
            author_id: 9,
            author_name: "poster".into(),
            helper_post: true,
            content: "@everyone line one\nline two".into(),
            attachments: vec!["https://cdn.discordapp.com/a.png".into()],
        };
        let payload = report_payload(
            "R-0000ABCD",
            5,
            "reporter",
            1,
            2,
            3,
            Some(&snapshot),
            "  It is illegal because...  ",
            Utc::now(),
        );
        assert_eq!(payload["allowed_mentions"]["parse"], serde_json::json!([]));
        let embed = &payload["embeds"][0];
        assert_eq!(embed["title"], "Content report R-0000ABCD");
        assert_eq!(embed["description"], "> @everyone line one\n> line two");
        let text = embed["fields"].to_string();
        for needle in [
            "5 (reporter)",
            "https://discord.com/channels/1/2/3",
            "9 (poster) - Vozen Helper's own post",
            "It is illegal because...",
            "https://cdn.discordapp.com/a.png",
        ] {
            assert!(text.contains(needle), "{needle} in {text}");
        }
        for field in embed["fields"].as_array().unwrap() {
            assert!(field["value"].as_str().unwrap().chars().count() <= 1_024);
        }
        let without = report_payload("R-1", 5, "r", 1, 2, 3, None, "why", Utc::now());
        assert!(
            without["embeds"][0]["description"]
                .as_str()
                .unwrap()
                .contains("could not be read")
        );
    }

    #[test]
    fn reporters_and_the_operator_channel_are_rate_limited() {
        let mut log = HashMap::new();
        let mut global = VecDeque::new();
        let now = Instant::now();
        for _ in 0..5 {
            assert!(within_budget(&mut log, &mut global, 1, now));
        }
        assert!(!within_budget(&mut log, &mut global, 1, now));
        assert!(within_budget(
            &mut log,
            &mut global,
            1,
            now + Duration::from_secs(60 * 60)
        ));
        let mut log = HashMap::new();
        let mut global = VecDeque::new();
        for user in 0..60 {
            assert!(within_budget(&mut log, &mut global, user, now));
        }
        assert!(!within_budget(&mut log, &mut global, 999, now));
    }

    #[test]
    fn texts_fit_discord_limits() {
        for locale in ["en-US", "pt-BR"] {
            assert!(modal_title(locale).chars().count() <= 45);
            assert!(reason_label(locale).chars().count() <= 45);
            assert!(reason_placeholder(locale).chars().count() <= 100);
            assert!(received_text(locale, "R-00000000").contains("R-00000000"));
        }
        let command = serde_json::to_value(report_menu_command()).unwrap();
        assert_eq!(command["type"], 3);
        assert_eq!(command["contexts"], serde_json::json!([0]));
    }
}
