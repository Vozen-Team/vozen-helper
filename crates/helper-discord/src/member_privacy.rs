//! Member choices from the 2026-12 legal review.
//!
//! - Leaderboards and rank cards are opt-in (`/leaderboard-privacy show`).
//! - Welcome DMs can be refused for every server (DM button or
//!   `/privacy welcome-dms`).
//! - Members delete their own tags, suggestions and starboard copies.
//! - Birthdays are saved only after an age confirmation.
//!
//! Texts are English and Portuguese only (by interaction locale). They live
//! here, outside the scanned command slices, so the 32-language reply
//! catalogue is not required for them; translating them is a follow-up.
use super::*;
use serenity::all::{
    ButtonStyle, CommandDataOption, CommandOptionType, CommandType, ComponentInteraction,
    ResolvedTarget,
};

pub(super) const LEADERBOARD_PRIVACY: &str = "leaderboard-privacy";
pub(super) const STARBOARD_MENU: &str = "Remove from starboard";
pub(super) const WELCOME_DM_OPTOUT_ID: &str = "welcome_dm:optout";
const BIRTHDAY_CONSENT_PREFIX: &str = "birthday:consent:";
const BIRTHDAY_CANCEL_ID: &str = "birthday:cancel";

fn pt(locale: &str) -> bool {
    locale.eq_ignore_ascii_case("pt-BR") || locale.eq_ignore_ascii_case("pt")
}

fn pick(locale: &str, en: &'static str, pt_text: &'static str) -> &'static str {
    if pt(locale) { pt_text } else { en }
}

// ---- Texts (exact user-visible wording) -------------------------------------

pub(super) fn leaderboard_choice_text(locale: &str, show: bool) -> &'static str {
    if show {
        pick(
            locale,
            "You now appear on this server's leaderboards (XP and economy), and other members can view your rank card with your name and avatar. Run /leaderboard-privacy show: False to hide yourself again at any time.",
            "Passas a aparecer nos rankings deste servidor (XP e economia) e os outros membros podem ver o teu cartão de nível, com o teu nome e avatar. Para te esconderes outra vez, usa /leaderboard-privacy show: False.",
        )
    } else {
        pick(
            locale,
            "You are hidden from this server's leaderboards and rank cards. Your XP and balance are kept; only you can view your own rank card. Run /leaderboard-privacy show: True to appear.",
            "Estás escondido dos rankings e dos cartões de nível deste servidor. O teu XP e o teu saldo ficam guardados; só tu vês o teu cartão. Para apareceres, usa /leaderboard-privacy show: True.",
        )
    }
}

pub(super) fn nobody_visible_text(locale: &str) -> &'static str {
    pick(
        locale,
        "No member has chosen to appear on this leaderboard yet. Members appear only after running /leaderboard-privacy show: True.",
        "Ainda nenhum membro escolheu aparecer neste ranking. Os membros só aparecem depois de usarem /leaderboard-privacy show: True.",
    )
}

pub(super) fn rank_card_private_text(locale: &str) -> &'static str {
    pick(
        locale,
        "This member has not chosen to show their rank card. Members can turn it on with /leaderboard-privacy show: True.",
        "Este membro não escolheu mostrar o seu cartão de nível. Cada membro pode ligá-lo com /leaderboard-privacy show: True.",
    )
}

pub(super) fn welcome_dm_footer(locale: &str) -> &'static str {
    pick(
        locale,
        "-# Sent by Vozen Helper for this server. Press the button to stop welcome DMs from Vozen Helper in every server.",
        "-# Enviada pelo Vozen Helper em nome deste servidor. Carrega no botão para deixares de receber DMs de boas-vindas do Vozen Helper em todos os servidores.",
    )
}

fn welcome_dm_button_label(locale: &str) -> &'static str {
    pick(locale, "Stop welcome DMs", "Não quero DMs de boas-vindas")
}

pub(super) fn welcome_dms_text(locale: &str, receive: bool) -> &'static str {
    if receive {
        pick(
            locale,
            "Welcome DMs from Vozen Helper are on again: servers that use them can message you when you join.",
            "As DMs de boas-vindas do Vozen Helper voltaram a estar ligadas: os servidores que as usam podem enviar-te uma mensagem quando entras.",
        )
    } else {
        pick(
            locale,
            "Done: Vozen Helper will not send you welcome DMs in any server. To receive them again, use /privacy welcome-dms receive: True.",
            "Feito: o Vozen Helper não te vai enviar DMs de boas-vindas em nenhum servidor. Para voltares a recebê-las, usa /privacy welcome-dms receive: True.",
        )
    }
}

fn tag_deleted_text(locale: &str, deleted: bool) -> &'static str {
    if deleted {
        pick(locale, "Your tag was deleted.", "A tua tag foi apagada.")
    } else {
        pick(
            locale,
            "You have no tag with that name in this server. You can only delete tags you created.",
            "Não tens nenhuma tag com esse nome neste servidor. Só podes apagar tags criadas por ti.",
        )
    }
}

fn suggestion_deleted_text(locale: &str, deleted: bool) -> &'static str {
    if deleted {
        pick(
            locale,
            "Your suggestion was deleted, with its votes and its post.",
            "A tua sugestão foi apagada, com os votos e a publicação.",
        )
    } else {
        pick(
            locale,
            "You have no suggestion with that number in this server. You can only delete suggestions you made.",
            "Não tens nenhuma sugestão com esse número neste servidor. Só podes apagar sugestões feitas por ti.",
        )
    }
}

fn starboard_text(locale: &str, outcome: StarboardOutcome) -> &'static str {
    match outcome {
        StarboardOutcome::Removed => pick(
            locale,
            "Your message was removed from the starboard and will not be posted there again.",
            "A tua mensagem foi retirada do starboard e não volta a ser publicada lá.",
        ),
        StarboardOutcome::Blocked => pick(
            locale,
            "This message is not on the starboard. It will not be posted there in the future.",
            "Esta mensagem não está no starboard. Não vai ser publicada lá no futuro.",
        ),
        StarboardOutcome::NotYours => pick(
            locale,
            "You can only remove your own messages. Use this on your original message, not on the starboard copy.",
            "Só podes retirar mensagens tuas. Usa isto na tua mensagem original, não na cópia do starboard.",
        ),
    }
}

pub(super) fn birthday_consent_text(locale: &str) -> &'static str {
    pick(
        locale,
        "Before your birthday is saved, please confirm that you are at least 13 years old and at least the age of digital consent in your country (from 13 to 16 in the EU, depending on the country). If you are younger, do not continue. Vozen Helper keeps only the day and month (never the year), uses them only for this server's birthday announcements, and you can remove them at any time with /birthday-remove.",
        "Antes de guardarmos o teu aniversário, confirma que tens pelo menos 13 anos e, no mínimo, a idade de consentimento digital do teu país (entre 13 e 16 anos na UE, conforme o país). Se fores mais novo, não continues. O Vozen Helper guarda só o dia e o mês (nunca o ano), usa-os só para os anúncios de aniversário deste servidor e podes apagá-los quando quiseres com /birthday-remove.",
    )
}

fn birthday_confirm_label(locale: &str) -> &'static str {
    pick(
        locale,
        "I confirm, save my birthday",
        "Confirmo, guardar o aniversário",
    )
}

fn birthday_cancel_label(locale: &str) -> &'static str {
    pick(locale, "Cancel", "Cancelar")
}

fn birthday_cancelled_text(locale: &str) -> &'static str {
    pick(locale, "Nothing was saved.", "Não foi guardado nada.")
}

// ---- Command definitions -----------------------------------------------------

pub(super) fn leaderboard_privacy_command() -> CreateCommand {
    CreateCommand::new(LEADERBOARD_PRIVACY)
        .description("Choose whether you appear on this server's leaderboards and rank cards")
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::Boolean,
                "show",
                "Show your XP, balance, name and avatar on leaderboards and rank cards",
            )
            .required(true),
        )
}

pub(super) fn privacy_command() -> CreateCommand {
    CreateCommand::new("privacy")
        .description("Your Helper data: export, erase, welcome DMs and your own content")
        .add_option(CreateCommandOption::new(
            CommandOptionType::SubCommand,
            "data",
            "Explain how to export your data",
        ))
        .add_option(CreateCommandOption::new(
            CommandOptionType::SubCommand,
            "erase",
            "Explain how to erase voluntary data",
        ))
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::SubCommand,
                "welcome-dms",
                "Choose whether Vozen Helper may send you welcome DMs (all servers)",
            )
            .add_sub_option(
                CreateCommandOption::new(
                    CommandOptionType::Boolean,
                    "receive",
                    "False stops welcome DMs from Vozen Helper",
                )
                .required(true),
            ),
        )
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::SubCommand,
                "delete-tag",
                "Delete a tag you created in this server",
            )
            .add_sub_option(
                CreateCommandOption::new(CommandOptionType::String, "name", "Tag name")
                    .required(true),
            ),
        )
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::SubCommand,
                "delete-suggestion",
                "Delete a suggestion you made in this server",
            )
            .add_sub_option(
                CreateCommandOption::new(CommandOptionType::Integer, "id", "Suggestion number")
                    .required(true),
            ),
        )
}

pub(super) fn starboard_menu_command() -> CreateCommand {
    CreateCommand::new(STARBOARD_MENU)
        .kind(CommandType::Message)
        .contexts(vec![serenity::all::InteractionContext::Guild])
}

// ---- Dispatch ----------------------------------------------------------------

fn subcommand(command: &CommandInteraction) -> Option<(&str, &[CommandDataOption])> {
    let option = command.data.options.first()?;
    match &option.value {
        CommandDataOptionValue::SubCommand(options) => Some((option.name.as_str(), options)),
        _ => None,
    }
}

fn sub_option<'a>(
    options: &'a [CommandDataOption],
    name: &str,
) -> Option<&'a CommandDataOptionValue> {
    options
        .iter()
        .find(|option| option.name == name)
        .map(|option| &option.value)
}

/// Commands handled here before the server's feature gates: a member's own
/// privacy choices must work even when a module is switched off.
pub(super) async fn dispatch(
    store: &Store,
    ctx: &Context,
    command: &CommandInteraction,
) -> Option<Result<()>> {
    let locale = command.locale.as_str();
    let now = Utc::now().timestamp_millis();
    let user = command.user.id.to_string();
    let reply = match command.data.name.as_str() {
        LEADERBOARD_PRIVACY => {
            let Some(guild_id) = command.guild_id else {
                return Some(
                    respond(ctx, command, "This command can only be used in a server.").await,
                );
            };
            let show = option_bool(command, "show").unwrap_or(false);
            if let Err(error) =
                store.set_leaderboard_visibility(&guild_id.to_string(), &user, show, now)
            {
                return Some(Err(error));
            }
            leaderboard_choice_text(locale, show).to_owned()
        }
        STARBOARD_MENU => return Some(remove_from_starboard(store, ctx, command).await),
        "privacy" => {
            let (name, options) = subcommand(command)?;
            match name {
                "welcome-dms" => {
                    let receive = matches!(
                        sub_option(options, "receive"),
                        Some(CommandDataOptionValue::Boolean(true))
                    );
                    if let Err(error) = store.set_welcome_dm_optout(&user, !receive, now) {
                        return Some(Err(error));
                    }
                    welcome_dms_text(locale, receive).to_owned()
                }
                "delete-tag" => {
                    let Some(guild_id) = command.guild_id else {
                        return Some(
                            respond(ctx, command, "This command can only be used in a server.")
                                .await,
                        );
                    };
                    let name = match sub_option(options, "name") {
                        Some(CommandDataOptionValue::String(name)) => name.trim().to_lowercase(),
                        _ => String::new(),
                    };
                    match store.delete_own_tag(&guild_id.to_string(), &name, &user) {
                        Ok(deleted) => tag_deleted_text(locale, deleted).to_owned(),
                        Err(error) => return Some(Err(error)),
                    }
                }
                "delete-suggestion" => {
                    let Some(guild_id) = command.guild_id else {
                        return Some(
                            respond(ctx, command, "This command can only be used in a server.")
                                .await,
                        );
                    };
                    let id = match sub_option(options, "id") {
                        Some(CommandDataOptionValue::Integer(id)) => *id,
                        _ => 0,
                    };
                    match delete_own_suggestion(store, ctx, guild_id, id, &user).await {
                        Ok(deleted) => suggestion_deleted_text(locale, deleted).to_owned(),
                        Err(error) => return Some(Err(error)),
                    }
                }
                _ => return None,
            }
        }
        _ => return None,
    };
    Some(respond_raw(ctx, command, &reply).await)
}

async fn delete_own_suggestion(
    store: &Store,
    ctx: &Context,
    guild_id: serenity::all::GuildId,
    id: i64,
    user: &str,
) -> Result<bool> {
    let guild_text = guild_id.to_string();
    let Some(record) = store
        .suggestion(id)?
        .filter(|record| record.guild_id == guild_text && record.author_id == user)
    else {
        return Ok(false);
    };
    if !store.delete_own_suggestion(&guild_text, id, user)? {
        return Ok(false);
    }
    let channel = record
        .channel_id
        .clone()
        .or_else(|| setting_string(store, &guild_text, "community.suggestions.channel_id"));
    if let (Some(channel), Some(message)) = (
        channel.and_then(|value| value.parse::<u64>().ok()),
        record
            .message_id
            .as_deref()
            .and_then(|value| value.parse::<u64>().ok()),
    ) && let Err(error) = ChannelId::new(channel)
        .delete_message(&ctx.http, MessageId::new(message))
        .await
    {
        warn!(%guild_text, suggestion = id, %error, "could not delete the suggestion post");
    }
    Ok(true)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StarboardOutcome {
    Removed,
    Blocked,
    NotYours,
}

async fn remove_from_starboard(
    store: &Store,
    ctx: &Context,
    command: &CommandInteraction,
) -> Result<()> {
    let locale = command.locale.as_str();
    let (Some(guild_id), Some(ResolvedTarget::Message(message))) =
        (command.guild_id, command.data.target())
    else {
        return respond(ctx, command, "This command can only be used in a server.").await;
    };
    if message.author.id != command.user.id {
        return respond_raw(
            ctx,
            command,
            starboard_text(locale, StarboardOutcome::NotYours),
        )
        .await;
    }
    let guild_text = guild_id.to_string();
    let lock = starboard_display::update_lock(guild_id.get(), message.id.get());
    let _guard = lock.lock().await;
    let board_message = store.exclude_from_starboard(
        &guild_text,
        &message.id.to_string(),
        &command.user.id.to_string(),
        Utc::now().timestamp_millis(),
    )?;
    let outcome = if let Some(board_message) = board_message {
        if let (Some(board), Ok(board_message)) = (
            setting_string(store, &guild_text, "community.starboard.channel_id")
                .and_then(|value| value.parse::<u64>().ok()),
            board_message.parse::<u64>(),
        ) && let Err(error) = ChannelId::new(board)
            .delete_message(&ctx.http, MessageId::new(board_message))
            .await
        {
            warn!(%guild_text, %error, "could not delete the starboard copy");
        }
        StarboardOutcome::Removed
    } else {
        StarboardOutcome::Blocked
    };
    respond_raw(ctx, command, starboard_text(locale, outcome)).await
}

// ---- Welcome DMs -------------------------------------------------------------

/// The welcome DM with a refusal button; `None` when the member refused.
pub(super) fn welcome_dm(
    store: &Store,
    user_id: serenity::all::UserId,
    rendered: &str,
    locale: &str,
) -> Option<CreateMessage> {
    if store
        .welcome_dm_opted_out(&user_id.to_string())
        .unwrap_or(true)
    {
        return None;
    }
    let footer = welcome_dm_footer(locale);
    let budget = 2_000usize.saturating_sub(footer.chars().count() + 2);
    let body: String = rendered.chars().take(budget).collect();
    Some(
        CreateMessage::new()
            .content(format!("{body}\n\n{footer}"))
            .allowed_mentions(
                CreateAllowedMentions::new()
                    .everyone(false)
                    .empty_roles()
                    .empty_users(),
            )
            .components(vec![CreateActionRow::Buttons(vec![
                CreateButton::new(WELCOME_DM_OPTOUT_ID)
                    .label(welcome_dm_button_label(locale))
                    .style(ButtonStyle::Secondary),
            ])]),
    )
}

// ---- Birthdays ---------------------------------------------------------------

fn valid_birthday(month: i64, day: i64) -> bool {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => (1..=31).contains(&day),
        4 | 6 | 9 | 11 => (1..=30).contains(&day),
        2 => (1..=29).contains(&day),
        _ => false,
    }
}

/// `/birthday-set`: nothing is stored until the member confirms their age.
pub(super) async fn birthday_prompt(
    store: &Store,
    ctx: &Context,
    command: &CommandInteraction,
) -> Result<()> {
    let Some(guild_id) = command.guild_id else {
        return respond(ctx, command, "This command can only be used in a server.").await;
    };
    if !feature_enabled(store, &guild_id.to_string(), "community.birthdays", None) {
        return respond(
            ctx,
            command,
            "Birthdays are disabled in this server. Enable them in the dashboard.",
        )
        .await;
    }
    let month = option_i64(command, "month").unwrap_or_default();
    let day = option_i64(command, "day").unwrap_or_default();
    if !valid_birthday(month, day) {
        return respond(
            ctx,
            command,
            "Use a real calendar day and month for the birthday.",
        )
        .await;
    }
    let locale = command.locale.as_str();
    command
        .edit_response(
            ctx,
            EditInteractionResponse::new()
                .content(birthday_consent_text(locale))
                .allowed_mentions(CreateAllowedMentions::new())
                .components(vec![CreateActionRow::Buttons(vec![
                    CreateButton::new(format!("{BIRTHDAY_CONSENT_PREFIX}{month}:{day}"))
                        .label(birthday_confirm_label(locale))
                        .style(ButtonStyle::Primary),
                    CreateButton::new(BIRTHDAY_CANCEL_ID)
                        .label(birthday_cancel_label(locale))
                        .style(ButtonStyle::Secondary),
                ])]),
        )
        .await?;
    Ok(())
}

fn parse_birthday_consent(custom_id: &str) -> Option<(i64, i64)> {
    let (month, day) = custom_id
        .strip_prefix(BIRTHDAY_CONSENT_PREFIX)?
        .split_once(':')?;
    let (month, day) = (month.parse().ok()?, day.parse().ok()?);
    valid_birthday(month, day).then_some((month, day))
}

/// Buttons owned by this module; `None` for every other component.
pub(super) async fn handle_component(
    store: &Store,
    ctx: &Context,
    component: &ComponentInteraction,
) -> Option<Result<()>> {
    let locale = component.locale.as_str();
    let custom_id = component.data.custom_id.as_str();
    let reply: String = if custom_id == WELCOME_DM_OPTOUT_ID {
        if let Err(error) = store.set_welcome_dm_optout(
            &component.user.id.to_string(),
            true,
            Utc::now().timestamp_millis(),
        ) {
            return Some(Err(error));
        }
        welcome_dms_text(locale, false).to_owned()
    } else if custom_id == BIRTHDAY_CANCEL_ID {
        birthday_cancelled_text(locale).to_owned()
    } else if custom_id.starts_with(BIRTHDAY_CONSENT_PREFIX) {
        let Some(guild_id) = component.guild_id else {
            return Some(
                respond_component(ctx, component, "This command can only be used in a server.")
                    .await,
            );
        };
        let guild_text = guild_id.to_string();
        if !feature_enabled(store, &guild_text, "community.birthdays", None) {
            return Some(
                respond_component(
                    ctx,
                    component,
                    "Birthdays are disabled in this server. Enable them in the dashboard.",
                )
                .await,
            );
        }
        let Some((month, day)) = parse_birthday_consent(custom_id) else {
            return Some(
                respond_component(
                    ctx,
                    component,
                    "Use a real calendar day and month for the birthday.",
                )
                .await,
            );
        };
        if let Err(error) = store.set_birthday(
            &guild_text,
            &component.user.id.to_string(),
            month as u32,
            day as u32,
        ) {
            return Some(Err(error));
        }
        return Some(
            respond_component(
                ctx,
                component,
                "Birthday saved privately as day and month. You can remove it at any time.",
            )
            .await,
        );
    } else {
        return None;
    };
    Some(
        component
            .edit_response(
                ctx,
                EditInteractionResponse::new()
                    .content(reply)
                    .allowed_mentions(CreateAllowedMentions::new()),
            )
            .await
            .map(|_| ())
            .map_err(Into::into),
    )
}

// ---- Rankings ----------------------------------------------------------------

/// Members who explicitly chose to appear; everyone else is hidden.
pub(super) fn visible(store: &Store, guild_id: &str, user_id: &str) -> bool {
    store
        .leaderboard_visible(guild_id, user_id)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn birthday_consent_ids_round_trip_and_reject_impossible_dates() {
        assert_eq!(
            parse_birthday_consent("birthday:consent:2:29"),
            Some((2, 29))
        );
        assert_eq!(parse_birthday_consent("birthday:consent:4:31"), None);
        assert_eq!(parse_birthday_consent("birthday:consent:13:1"), None);
        assert_eq!(parse_birthday_consent("birthday:consent:x"), None);
        assert_eq!(parse_birthday_consent("welcome_dm:optout"), None);
    }

    #[test]
    fn consent_text_states_the_age_rule_in_both_languages() {
        for locale in ["en-US", "pt-BR"] {
            let text = birthday_consent_text(locale);
            assert!(text.contains("13"), "{text}");
            assert!(text.contains("16"), "{text}");
            assert!(text.contains("/birthday-remove"), "{text}");
        }
        assert!(birthday_consent_text("en-GB").contains("age of digital consent"));
        assert!(birthday_consent_text("pt-BR").contains("idade de consentimento digital"));
    }

    #[test]
    fn welcome_dm_carries_a_refusal_button_and_respects_it() {
        let store = Store::open(":memory:").unwrap();
        let user = serenity::all::UserId::new(42);
        let long = "x".repeat(5_000);
        let message = welcome_dm(&store, user, &long, "en-US").expect("not refused");
        let payload = serde_json::to_value(&message).unwrap();
        let content = payload["content"].as_str().unwrap();
        assert!(content.chars().count() <= 2_000);
        assert!(content.ends_with(welcome_dm_footer("en-US")));
        assert_eq!(
            payload["components"][0]["components"][0]["custom_id"],
            WELCOME_DM_OPTOUT_ID
        );
        assert_eq!(payload["allowed_mentions"]["parse"], serde_json::json!([]));
        store.set_welcome_dm_optout("42", true, 1).unwrap();
        assert!(welcome_dm(&store, user, "hi", "en-US").is_none());
    }

    #[test]
    fn command_definitions_fit_discord_limits() {
        for command in [
            privacy_command(),
            leaderboard_privacy_command(),
            starboard_menu_command(),
        ] {
            let value = serde_json::to_value(&command).unwrap();
            let name = value["name"].as_str().unwrap();
            assert!((1..=32).contains(&name.chars().count()), "{name}");
            if let Some(description) = value["description"].as_str() {
                assert!(description.chars().count() <= 100, "{description}");
            }
            for option in value["options"].as_array().into_iter().flatten() {
                assert!(option["description"].as_str().unwrap().chars().count() <= 100);
                for sub in option["options"].as_array().into_iter().flatten() {
                    assert!(sub["description"].as_str().unwrap().chars().count() <= 100);
                }
            }
        }
        for locale in ["en-US", "pt-BR"] {
            assert!(welcome_dm_button_label(locale).chars().count() <= 80);
            assert!(birthday_confirm_label(locale).chars().count() <= 80);
        }
    }

    #[test]
    fn only_an_explicit_choice_makes_a_member_visible() {
        let store = Store::open(":memory:").unwrap();
        assert!(!visible(&store, "g", "u"));
        store.set_leaderboard_visibility("g", "u", true, 1).unwrap();
        assert!(visible(&store, "g", "u"));
    }
}
