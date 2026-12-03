use std::{collections::BTreeSet, sync::OnceLock};

const CLARIFY: &str = "Ask which public dashboard field label and section the user means. Do not guess a setting or ask for its current value, private configuration, identifiers, screenshots or account details.";
const MERGED_WELCOME: &str = "Explain that the former Canal de boas-vindas module has been merged into Boas-vindas in the current public Helper. Open Your account, Manage Vozen Helper, choose the server, then Features and Boas-vindas. The old module is a read alias and is not separately configurable. Configure the public welcome message and its optional orientation buttons together in Boas-vindas; this is one public message when a member joins, not a second guide welcome. Do not claim current settings or direct the user to enable or save the retired module.";

struct Field {
    id: String,
    label: String,
    public_label: String,
    product: String,
    source_scope: String,
    aliases: Vec<String>,
    scope_aliases: Vec<String>,
    intent_groups: Vec<Vec<String>>,
    action: String,
    localized_action: Option<LocalizedAction>,
}

struct LocalizedAction {
    portuguese: String,
    english: String,
}

fn normalize(text: &str) -> String {
    let letters: String = text
        .chars()
        .flat_map(char::to_lowercase)
        .map(|ch| match ch {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            'ý' | 'ÿ' => 'y',
            ch if ch.is_alphanumeric() => ch,
            _ => ' ',
        })
        .collect();
    // shortcut: canonicalize dashboard typos; extend only for another verified UI-word failure.
    letters
        .split_whitespace()
        .map(|word| {
            if one_typo(word, "dashboard") {
                "dashboard"
            } else {
                word
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn phrase(text: &str, phrase: &str) -> bool {
    super::contains_phrase(text, phrase)
}

fn mentions<'a>(text: &'a str, label: &'a str) -> impl Iterator<Item = (usize, usize)> + 'a {
    text.match_indices(label).filter_map(move |(start, _)| {
        let end = start + label.len();
        (!label.is_empty()
            && (start == 0 || text.as_bytes()[start - 1] == b' ')
            && (end == text.len() || text.as_bytes()[end] == b' '))
            .then_some((start, end))
    })
}

fn one_typo(left: &str, right: &str) -> bool {
    if !left.is_ascii() || !right.is_ascii() || left.len().abs_diff(right.len()) > 1 {
        return false;
    }
    let (left, right) = (left.as_bytes(), right.as_bytes());
    let same = left.iter().zip(right).take_while(|(a, b)| a == b).count();
    if same == left.len().min(right.len()) {
        return true;
    }
    match left.len().cmp(&right.len()) {
        std::cmp::Ordering::Less => left[same..] == right[same + 1..],
        std::cmp::Ordering::Greater => left[same + 1..] == right[same..],
        std::cmp::Ordering::Equal => {
            left[same + 1..] == right[same + 1..]
                || (same + 1 < left.len()
                    && left[same] == right[same + 1]
                    && left[same + 1] == right[same]
                    && left[same + 2..] == right[same + 2..])
        }
    }
}

pub(super) fn concept_matches(text: &str, concept: &str) -> bool {
    phrase(text, concept)
        || (concept.len() >= 6
            && !concept.contains(' ')
            && text
                .split_whitespace()
                .filter(|word| !matches!(*word, "vozen" | "tts" | "helper" | "music"))
                .any(|word| one_typo(word, concept)))
}

pub(super) fn without_public_ui_labels(text: &str) -> String {
    let mut sentence = format!(" {text} ");
    for field in fields()
        .iter()
        .filter(|field| field.public_label.contains(' '))
    {
        let label = super::language_prose(&field.public_label.to_lowercase());
        sentence = sentence.replace(&format!(" {label} "), " ");
    }
    sentence.trim().to_owned()
}

pub(super) fn has_context(text: &str) -> bool {
    let normalized = normalize(text);
    phrase(&normalized, "painel")
        || phrase(&normalized, "site")
        || ["dashboard", "website"]
            .iter()
            .any(|word| concept_matches(&normalized, word))
}

fn helper_stats_refresh_field(text: &str) -> Option<&'static Field> {
    if super::has_slash_command(text) {
        return None;
    }
    let normalized = normalize(text);
    let matches = |terms: &[&str]| terms.iter().any(|term| concept_matches(&normalized, term));
    let template = matches(&["channel name", "nome do canal"])
        && [
            "{count}",
            "{members}",
            "{messages}",
            "{joins}",
            "{leaves}",
            "{days}",
        ]
        .iter()
        .any(|placeholder| text.contains(placeholder));
    let live_counter = template
        || matches(&[
            "member counter",
            "live counter",
            "stats counter",
            "statistics counter",
            "contador de membros",
            "contador de estatisticas",
            "contador ao vivo",
        ])
        || (matches(&["contador"]) && matches(&["membros"]));
    let timing = matches(&[
        "interval",
        "intervalo",
        "minimum refresh",
        "how often",
        "refresh frequency",
        "frequencia",
        "de quanto em quanto tempo",
    ]);
    let stats_module = matches(&["stats channels", "canais de estatisticas"]);
    if !(live_counter && (timing || matches(&["minutes", "minutos"])) || stats_module && timing)
        || matches(&["reporting window", "janela de relatorios"])
    {
        return None;
    }
    fields()
        .iter()
        .find(|field| field.id == "Helper/insights.stats/intervalMinutes")
}

pub(super) fn helper_stats_refresh_action(text: &str) -> Option<&'static str> {
    helper_stats_refresh_field(text).map(|field| field.action.as_str())
}

fn fields() -> &'static [Field] {
    static FIELDS: OnceLock<Vec<Field>> = OnceLock::new();
    FIELDS.get_or_init(|| {
        let values: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("ticket_ai_dashboard_fields.json"))
                .expect("validated bundled public field catalogue");
        values
            .into_iter()
            .map(|value| {
                let text = |key: &str| value[key].as_str().expect("public field string").to_owned();
                let aliases = |key: &str| {
                    value[key]
                        .as_array()
                        .expect("public field aliases")
                        .iter()
                        .map(|alias| normalize(alias.as_str().expect("public alias string")))
                        .collect()
                };
                let id = text("id");
                let mut scope_aliases: Vec<String> = aliases("scope_aliases");
                if id.starts_with("Helper/protection.antispam/") {
                    scope_aliases.extend(
                        ["spam protection", "protecao contra spam", "spam"].map(str::to_owned),
                    );
                }
                Field {
                    source_scope: normalize(id.split('/').nth(1).expect("public field scope")),
                    id,
                    label: normalize(&text("label")),
                    public_label: text("label"),
                    product: text("product"),
                    aliases: aliases("aliases"),
                    scope_aliases,
                    intent_groups: value
                        .get("intent_groups")
                        .and_then(serde_json::Value::as_array)
                        .map(|groups| {
                            groups
                                .iter()
                                .map(|group| {
                                    group
                                        .as_array()
                                        .expect("public concept group")
                                        .iter()
                                        .map(|term| {
                                            normalize(term.as_str().expect("public concept"))
                                        })
                                        .collect()
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                    action: text("action"),
                    localized_action: value.get("localized_action").map(|localized| {
                        let guidance = |language| {
                            localized[language]
                                .as_str()
                                .expect("localized public field guidance")
                                .to_owned()
                        };
                        LocalizedAction {
                            portuguese: guidance("Portuguese"),
                            english: guidance("English"),
                        }
                    }),
                }
            })
            .collect()
    })
}

enum Selection {
    Field(&'static Field),
    Clarify(Vec<&'static Field>),
    None,
}

fn tts_reading_field(text: &str) -> Option<&'static Field> {
    if super::has_slash_command(text)
        || super::named_ticket_products(text).any(|product| product != "TTS")
    {
        return None;
    }
    let normalized = normalize(text);
    let mut matched = fields().iter().filter(|field| match field.id.as_str() {
        "TTS/server/readBots"
        | "TTS/server/greetOnJoin"
        | "TTS/server/streakAnnounce"
        | "TTS/server/antispam" => field.aliases.iter().any(|alias| phrase(&normalized, alias)),
        "TTS/server/xsaid" => {
            (has_context(text)
                || [
                    "o meu nome antes de cada mensagem",
                    "says my name before each message",
                    "says the name before every message",
                ]
                .iter()
                .any(|term| phrase(&normalized, term)))
                && field.aliases.iter().any(|alias| phrase(&normalized, alias))
        }
        "TTS/server/soundboard"
        | "TTS/server/locale"
        | "TTS/server/translationEnabled"
        | "TTS/server/votePromos" => {
            !field.intent_groups.is_empty()
                && field
                    .intent_groups
                    .iter()
                    .all(|group| group.iter().any(|term| concept_matches(&normalized, term)))
        }
        _ => false,
    });
    let field = matched.next()?;
    matched.next().is_none().then_some(field)
}

pub(super) fn tts_reading_action(text: &str) -> Option<&'static str> {
    tts_reading_field(text).map(|field| field.action.as_str())
}

pub(super) fn has_tts_channel_profile_context(text: &str) -> bool {
    let normalized = normalize(text);
    [
        "channel profile",
        "channel profiles",
        "channel override",
        "perfil de canal",
        "perfis de canal",
        "perfis dos canais",
    ]
    .iter()
    .any(|term| phrase(&normalized, term))
}

fn tts_channel_profile_field(text: &str) -> Option<&'static Field> {
    if super::has_slash_command(text) || !has_tts_channel_profile_context(text) {
        return None;
    }
    match select(&format!("dashboard `channel_profile` {text}"), "TTS") {
        Selection::Field(field) if field.source_scope == "channel profile" => Some(field),
        _ => None,
    }
}

pub(super) fn tts_channel_profile_action(text: &str) -> Option<&'static str> {
    tts_channel_profile_field(text).map(|field| field.action.as_str())
}

fn helper_suggestions_field(text: &str) -> Option<&'static Field> {
    let matches = |terms: &[&str]| terms.iter().any(|term| concept_matches(text, term));
    if !matches(&["suggestion", "suggestions", "sugestao", "sugestoes"]) {
        return None;
    }
    let id = if matches(&[
        "anonymous",
        "anonymously",
        "anonymity",
        "anonima",
        "anonimas",
        "anonimo",
        "anonimos",
        "hide author",
        "ocultar o autor",
        "esconder o autor",
    ]) {
        "Helper/community.suggestions/anonymous"
    } else if matches(&[
        "staff channel",
        "staff notification",
        "staff copy",
        "canal privado da equipa",
        "canal da equipa",
        "avisar a equipa",
        "copia para a equipa",
    ]) {
        "Helper/community.suggestions/staffChannel"
    } else if matches(&[
        "required role",
        "role required",
        "need the role",
        "cargo necessario",
        "cargo obrigatorio",
        "cargo de que preciso",
        "precisa de um cargo",
        "preciso de cargo",
        "membros sem cargo",
    ]) {
        "Helper/community.suggestions/requiredRole"
    } else if matches(&[
        "cooldown",
        "waiting time",
        "wait between",
        "tempo de espera",
        "intervalo",
        "horas entre sugestoes",
        "quanto tempo tenho de esperar",
    ]) {
        "Helper/community.suggestions/cooldownHours"
    } else if matches(&[
        "voting mode",
        "support only",
        "downvote",
        "downvotes",
        "against button",
        "modo de votacao",
        "votos a favor",
        "votos contra",
        "apenas apoiar",
        "botao contra",
        "botao de nao apoiar",
    ]) {
        "Helper/community.suggestions/voteMode"
    } else if matches(&[
        "where does",
        "which channel",
        "suggestion channel",
        "destination",
        "em que canal",
        "em qual canal",
        "canal de sugestoes",
        "destino",
        "onde vao parar",
        "canal predefinido",
    ]) {
        "Helper/community.suggestions/channel"
    } else {
        return None;
    };
    fields().iter().find(|field| field.id == id)
}

fn helper_achievement_field(text: &str) -> Option<&'static Field> {
    if super::has_slash_command(text) && !super::matches_slash_command(text, "/achievements") {
        return None;
    }
    let text = normalize(text);
    let matches = |terms: &[&str]| terms.iter().any(|term| phrase(&text, term));
    let reward = matches(&[
        "role",
        "roles",
        "reward role",
        "cargo",
        "cargos",
        "cargo de recompensa",
    ]);
    if !reward
        && !matches(&[
            "xp",
            "threshold",
            "thresholds",
            "limite",
            "limiar",
            "marco de xp",
        ])
    {
        return None;
    }
    let tiers: &[(&str, &[&str])] = &[
        ("first", &["first steps", "primeiros passos"]),
        ("regular", &["regular"]),
        (
            "pillar",
            &["community pillar", "pilar da comunidade", "pilar"],
        ),
    ];
    let tier = tiers
        .iter()
        .filter_map(|(tier, names)| {
            let start = names
                .iter()
                .filter_map(|name| mentions(&text, name).next().map(|(start, _)| start))
                .min()?;
            Some((start, *tier))
        })
        .min_by_key(|(start, _)| *start)?
        .1;
    if tier == "regular"
        && !matches(&[
            "achievement",
            "achievements",
            "conquista",
            "conquistas",
            "threshold",
            "limite",
            "recompensa",
        ])
    {
        return None;
    }
    let suffix = if reward { "RewardRole" } else { "Threshold" };
    let id = format!("Helper/community.achievements/{tier}{suffix}");
    fields().iter().find(|field| field.id == id)
}

fn helper_temporary_room_scope(text: &str) -> Option<String> {
    if super::has_slash_command(text) && !super::matches_slash_command(text, "/temp-channel") {
        return None;
    }
    let text = normalize(text);
    [
        "temp channel",
        "temp channels",
        "temporary voice room",
        "temporary voice rooms",
        "temporary voice channel",
        "temporary voice channels",
        "creator channel",
        "sala temporaria",
        "salas temporarias",
        "sala de voz temporaria",
        "salas de voz temporarias",
        "canal de voz temporario",
        "canais de voz temporarios",
        "canais temporarios",
        "sala privada temporaria",
        "salas privadas temporarias",
        "private temporary room",
    ]
    .iter()
    .any(|term| concept_matches(&text, term))
    .then_some(text)
}

fn helper_temporary_room_field(text: &str) -> Option<&'static Field> {
    let text = helper_temporary_room_scope(text)?;
    let matches = |terms: &[&str]| terms.iter().any(|term| concept_matches(&text, term));
    let id = if matches(&["category", "categoria"]) {
        "Helper/utility.temp_channels/categoryId"
    } else if matches(&[
        "room name",
        "display name",
        "name template",
        "name of each",
        "nome das salas",
        "nome da sala",
        "nome do membro",
        "modelo do nome",
        "default name",
        "nome predefinido",
    ]) {
        "Helper/utility.temp_channels/nameTemplate"
    } else if matches(&[
        "maximum active rooms",
        "cap",
        "room limit",
        "lower the limit",
        "how many",
        "limite das salas",
        "limite de salas",
        "quantas salas",
        "maximo de salas",
    ]) {
        "Helper/utility.temp_channels/maxActive"
    } else {
        return None;
    };
    fields().iter().find(|field| field.id == id)
}

pub(super) fn helper_temporary_room_action(text: &str) -> Option<&'static str> {
    let normalized = helper_temporary_room_scope(text)?;
    let matches = |terms: &[&str]| terms.iter().any(|term| concept_matches(&normalized, term));
    if matches(&[
        "nothing happens",
        "not moved",
        "doesn't move me",
        "does not move me",
        "nao sou movido",
        "nao me move",
        "nao acontece nada",
    ]) {
        return Some(super::HELPER_TEMP_ROOM_JOIN_DIAGNOSTICS);
    }
    if matches(&[
        "disappear",
        "get deleted",
        "delete the room",
        "last person",
        "last member",
        "when i leave",
        "desaparece",
        "ultima pessoa",
        "ultimo membro",
    ]) {
        return Some(super::HELPER_TEMP_ROOM_CLEANUP);
    }
    if matches(&[
        "private room",
        "automatically private",
        "private by default",
        "sala privada",
        "privada por defeito",
        "outros conseguem entrar",
    ]) {
        return Some(super::HELPER_TEMP_ROOM_ACCESS);
    }
    helper_temporary_room_field(text).map(|field| field.action.as_str())
}

fn helper_reminder_field(text: &str) -> Option<&'static Field> {
    if super::has_slash_command(text) && !super::matches_slash_command(text, "/remind") {
        return None;
    }
    let text = normalize(text);
    let matches = |terms: &[&str]| terms.iter().any(|term| concept_matches(&text, term));
    if !matches(&[
        "reminder",
        "reminders",
        "remind",
        "lembrete",
        "lembretes",
        "temporizadores",
    ]) || matches(&[
        "event reminder",
        "event reminders",
        "lembrete de evento",
        "lembretes de eventos",
    ]) {
        return None;
    }
    let id = if matches(&[
        "maximum repeats",
        "repeats total",
        "after the first",
        "repeticoes",
        "primeiro aviso",
        "primeiro envio",
        "quantas repeticoes",
    ]) {
        "Helper/utility.reminders/maxRecurrences"
    } else if matches(&[
        "maximum message length",
        "characters",
        "caracteres",
        "char limit",
        "texto longo",
        "texto do meu lebrete e grande demais",
        "grande demais",
        "texto demasiado longo",
    ]) {
        "Helper/utility.reminders/maxTextLength"
    } else if matches(&[
        "maximum delay",
        "how far ahead",
        "longest delay",
        "delay limit",
        "prazo maximo",
        "quanto tempo antes",
        "limite de horas",
    ]) {
        "Helper/utility.reminders/maxDelayHours"
    } else if matches(&[
        "turn off mentions",
        "without a mention",
        "when it fires",
        "dont ping",
        "don't ping",
        "desligar a mencao",
        "sem mencionar",
        "sem mencao",
        "o aviso no mesmo canal",
    ]) {
        "Helper/utility.reminders/notifyUser"
    } else if matches(&[
        "turn off recurring",
        "allow recurring reminders",
        "existing weekly",
        "desativar so a repeticao",
        "desligar a repeticao",
        "semanais ja agendados",
    ]) {
        "Helper/utility.reminders/allowRecurring"
    } else if matches(&[
        "reminder timezone",
        "time zone",
        "fuso dos lembretes",
        "mudar o fuso",
        "daylight saving",
        "hora de verao",
    ]) && matches(&[
        "changing",
        "change",
        "already scheduled",
        "relative",
        "saving",
        "mudar",
        "ja esta agendado",
        "verao",
        "ja marcado",
    ]) {
        "Helper/utility.reminders/timezone"
    } else {
        return None;
    };
    fields().iter().find(|field| field.id == id)
}

pub(super) fn helper_reminder_action(text: &str) -> Option<&'static str> {
    helper_reminder_field(text).map(|field| field.action.as_str())
}

fn helper_community_field(text: &str) -> Option<&'static Field> {
    if let Some(field) = helper_achievement_field(text) {
        return Some(field);
    }
    if super::has_slash_command(text) {
        return None;
    }
    let normalized = normalize(text);
    if let Some(field) = helper_suggestions_field(&normalized) {
        return Some(field);
    }
    if ![
        "xp",
        "level up",
        "levels up",
        "subiu de nivel",
        "subida de nivel",
        "sobe de nivel",
        "starboard",
        "mural de estrelas",
    ]
    .iter()
    .any(|term| concept_matches(&normalized, term))
    {
        return None;
    }
    let field = match select(&format!("dashboard {text}"), "Helper") {
        Selection::Field(field) => field,
        Selection::Clarify(fields)
            if fields.len() == 2
                && fields.iter().all(|field| {
                    matches!(
                        field.id.as_str(),
                        "Helper/community.levels/xpMin" | "Helper/community.levels/xpMax"
                    )
                }) =>
        {
            fields[0]
        }
        _ => return None,
    };
    (field.id.starts_with("Helper/community.levels/")
        || field.id.starts_with("Helper/community.starboard/"))
    .then_some(field)
}

pub(super) fn helper_community_action(text: &str) -> Option<&'static str> {
    helper_community_field(text).map(|field| field.action.as_str())
}

fn helper_ticket_settings_field(text: &str) -> Option<&'static Field> {
    if super::has_slash_command(text) {
        return None;
    }
    let normalized = normalize(text);
    if !["ticket", "tickets"]
        .iter()
        .any(|term| concept_matches(&normalized, term))
    {
        return None;
    }
    match select(&format!("dashboard `support.tickets` {text}"), "Helper") {
        Selection::Field(field) if field.id.starts_with("Helper/support.tickets/") => Some(field),
        Selection::Clarify(fields)
            if fields.len() == 2
                && fields
                    .iter()
                    .any(|field| field.id == "Helper/support.tickets/categoryId") =>
        {
            fields
                .into_iter()
                .find(|field| field.id == "Helper/support.tickets/panelChannel")
        }
        _ => None,
    }
}

pub(super) fn helper_ticket_settings_action(text: &str) -> Option<&'static str> {
    helper_ticket_settings_field(text).map(|field| field.action.as_str())
}

fn helper_welcome_field(text: &str) -> Option<&'static Field> {
    if super::has_slash_command(text) || super::asks_comparison(text) {
        return None;
    }
    let normalized = normalize(text);
    if !["welcome", "boas vindas", "farewell", "goodbye", "despedida"]
        .iter()
        .any(|term| phrase(&normalized, term))
        && !(phrase(&normalized, "boas") && concept_matches(&normalized, "vindas"))
    {
        return None;
    }
    if phrase(&normalized, "canal de boas vindas")
        && ["onde esta", "old", "former", "antigo", "missing"]
            .iter()
            .any(|term| phrase(&normalized, term))
    {
        return None;
    }
    match select(&format!("dashboard `support.welcome` {text}"), "Helper") {
        Selection::Field(field) if field.id.starts_with("Helper/support.welcome/") => Some(field),
        Selection::Clarify(fields)
            if fields.len() == 2
                && fields
                    .iter()
                    .any(|field| field.id == "Helper/support.welcome/dmMessage") =>
        {
            fields.into_iter().find(|field| {
                matches!(
                    field.id.as_str(),
                    "Helper/support.welcome/sendDm" | "Helper/support.welcome/templateId"
                )
            })
        }
        Selection::None
            if phrase(&normalized, "welcome channel")
                || phrase(&normalized, "canal de boas vindas") =>
        {
            fields()
                .iter()
                .find(|field| field.id == "Helper/support.welcome/channel")
        }
        _ => None,
    }
}

pub(super) fn helper_welcome_action(text: &str) -> Option<&'static str> {
    helper_welcome_field(text).map(|field| field.action.as_str())
}

fn helper_saved_response_field(text: &str) -> Option<&'static Field> {
    if super::has_slash_command(text)
        || super::named_ticket_products(text).any(|product| product != "Helper")
    {
        return None;
    }
    let normalized = normalize(text);
    let custom = [
        "custom commands",
        "custom command",
        "comandos personalizados",
        "comando personalizado",
    ]
    .iter()
    .any(|term| phrase(&normalized, term));
    let workflows = [
        "workflow",
        "workflows",
        "automation",
        "automations",
        "automacao",
        "automacoes",
    ]
    .iter()
    .any(|term| concept_matches(&normalized, term));
    let scope = match (custom, workflows) {
        (true, false) => "management.custom_commands",
        (false, true) => "management.workflows",
        _ => return None,
    };
    match select(&format!("dashboard `{scope}` {text}"), "Helper") {
        Selection::Field(field) => Some(field),
        _ => None,
    }
}

pub(super) fn helper_saved_response_action(text: &str) -> Option<&'static str> {
    helper_saved_response_field(text).map(|field| field.action.as_str())
}

fn tts_music_bot_profile_field(text: &str, product: &str) -> Option<&'static Field> {
    if !matches!(product, "TTS" | "Music") || super::has_slash_command(text) {
        return None;
    }
    let normalized = normalize(text);
    let mentions = |phrases: &[&str]| phrases.iter().any(|term| phrase(&normalized, term));
    let bot_profile = mentions(&["bot profile", "perfil do bot"]);
    let personal = mentions(&[
        "my discord display name",
        "my discord nickname",
        "my display name",
        "my discord avatar",
        "my profile picture",
        "my voice",
        "meu nome de exibicao",
        "meu nome do discord",
        "meu avatar",
        "minha foto de perfil",
        "minha voz",
    ]);
    let editing = mentions(&[
        "change",
        "set",
        "use",
        "replace",
        "upload",
        "trocar",
        "mudar",
        "por",
        "enviar",
        "carregar",
        "como meto",
        "como altero",
    ]) || product == "Music"
        && mentions(&["mudo", "altero", "troco", "envio", "carrego"]);
    if product == "Music" && !personal {
        let restore = mentions(&[
            "restore vozen profile",
            "restaurar perfil vozen",
            "repor perfil vozen",
        ]);
        let only_name =
            mentions(&[
                "only the display name",
                "just the display name",
                "so o nome",
                "apenas o nome",
            ]) && mentions(&["reset", "restore", "clear", "repor", "restaurar", "limpar"]);
        let image = mentions(&["avatar", "banner", "foto do bot", "imagem de perfil"]);
        let remove_single = image
            && mentions(&["only", "just", "so", "apenas"])
            && mentions(&[
                "remove", "clear", "restore", "reset", "remover", "apagar", "repor",
            ]);
        let undo = mentions(&[
            "undo avatar selection",
            "undo banner selection",
            "anular selecao de avatar",
            "anular selecao de banner",
        ]);
        let full_reset = bot_profile
            && mentions(&[
                "restore the profile",
                "reset the profile",
                "repor o perfil",
                "restaurar o perfil",
            ]);
        let key = if restore {
            Some("restore")
        } else if only_name {
            Some("nick")
        } else if undo || remove_single {
            Some("undo_selection")
        } else if full_reset {
            Some("restore")
        } else {
            None
        };
        if let Some(key) = key {
            let id = format!("Music/bot_profile/{key}");
            return fields().iter().find(|field| field.id == id);
        }
    }
    if !bot_profile && (!editing || personal) {
        return None;
    }
    let nick = mentions(&[
        "display name",
        "nickname",
        "bot name",
        "bot s name",
        "nome de exibicao",
        "nome apresentado",
        "nome do bot",
        "alcunha",
    ]) || mentions(&["another name", "outro nome"]) && mentions(&["server", "servidor"]);
    let avatar = concept_matches(&normalized, "avatar")
        || mentions(&[
            "profile picture",
            "profile photo",
            "foto do bot",
            "foto de perfil",
        ]);
    let banner = concept_matches(&normalized, "banner");
    let field = match (nick, avatar, banner) {
        (true, false, false) => "nick",
        (false, true, _) => "avatar",
        (false, false, true) => "banner",
        _ => return None,
    };
    let id = format!("{product}/bot_profile/{field}");
    fields().iter().find(|f| f.id == id)
}

pub(super) fn tts_music_bot_profile_action(text: &str, product: &str) -> Option<&'static str> {
    tts_music_bot_profile_field(text, product).map(|field| field.action.as_str())
}

fn select(text: &str, product: &str) -> Selection {
    if product == "Helper"
        && let Some(field) = helper_stats_refresh_field(text)
    {
        return Selection::Field(field);
    }
    let normalized = normalize(text);
    let mut command_text = text.to_lowercase();
    for field in fields()
        .iter()
        .filter(|field| field.product == product && field.public_label.contains('/'))
    {
        command_text = command_text.replace(&field.public_label.to_lowercase(), " ");
    }
    if super::has_slash_command(&command_text) || !has_context(text) {
        return Selection::None;
    }
    let mut candidates: Vec<_> = fields().iter().filter(|f| f.product == product).collect();
    let quoted: Vec<_> = text.split('`').skip(1).step_by(2).map(normalize).collect();
    let scopes: BTreeSet<_> = quoted
        .iter()
        .filter(|q| candidates.iter().any(|f| f.source_scope == **q))
        .cloned()
        .collect();
    if scopes.len() > 1 {
        return Selection::Clarify(Vec::new());
    }
    let mut scope_known = false;
    if let Some(scope) = scopes.first() {
        candidates.retain(|f| f.source_scope.as_str() == scope.as_str());
        scope_known = true;
    } else {
        let padded = format!(" {normalized} ");
        let mut label_spans = BTreeSet::new();
        for field in &candidates {
            for span in mentions(&padded, &field.label) {
                label_spans.insert(span);
            }
        }
        let mut matches = BTreeSet::new();
        for field in &candidates {
            for alias in &field.scope_aliases {
                for (start, end) in mentions(&padded, alias) {
                    // Words inside a field label do not independently name its section.
                    if !label_spans.iter().any(|(label_start, label_end)| {
                        *label_start <= start
                            && *label_end >= end
                            && label_end - label_start > alias.len()
                    }) {
                        matches.insert((start, end, alias.as_str()));
                    }
                }
            }
        }
        // A section name inside a longer section name is not a second mention.
        let specific: BTreeSet<_> = matches
            .iter()
            .filter(|(start, end, _)| {
                !matches.iter().any(|(other_start, other_end, _)| {
                    other_start <= start
                        && other_end >= end
                        && (other_start < start || other_end > end)
                })
            })
            .map(|(_, _, alias)| *alias)
            .collect();
        let mut explicit = BTreeSet::new();
        for (start, _, alias) in &matches {
            if !specific.contains(alias) {
                continue;
            }
            let before = padded[..*start].trim_end();
            let direct = [
                " in",
                " in the",
                " em",
                " no",
                " na",
                " section",
                " secção",
                " secao",
            ]
            .iter()
            .any(|prefix| before.ends_with(prefix));
            let coordinated = matches.iter().any(|(_, previous_end, previous_alias)| {
                previous_end <= start
                    && explicit.contains(previous_alias)
                    && ["and", "e", "or", "ou"].contains(&padded[*previous_end..*start].trim())
            });
            if direct || coordinated {
                explicit.insert(*alias);
            }
        }
        let hint = |field: &&Field| {
            field
                .scope_aliases
                .iter()
                .filter(|alias| specific.contains(alias.as_str()))
                .map(|alias| {
                    if explicit.contains(alias.as_str()) {
                        3
                    } else if matches!(alias.as_str(), "server" | "servidor") {
                        1
                    } else {
                        2
                    }
                })
                .max()
                .unwrap_or(0)
        };
        let highest = candidates.iter().map(hint).max().unwrap_or(0);
        if highest > 0 {
            candidates.retain(|field| hint(field) == highest);
            scope_known = true;
        }
    }
    let quoted_fields: Vec<_> = quoted
        .iter()
        .filter(|q| {
            !scopes.contains(*q) && !candidates.iter().any(|f| f.scope_aliases.contains(*q))
        })
        .collect();
    if !quoted_fields.is_empty() {
        if quoted_fields.iter().any(|quoted| {
            !candidates
                .iter()
                .any(|field| field.aliases.contains(*quoted))
        }) {
            return Selection::Clarify(Vec::new());
        }
        let exact: Vec<_> = candidates
            .iter()
            .copied()
            .filter(|f| quoted_fields.iter().any(|q| f.aliases.contains(*q)))
            .collect();
        return match exact.as_slice() {
            [field] => Selection::Field(*field),
            _ => Selection::Clarify(exact),
        };
    }
    if scope_known {
        let labeled: Vec<_> = candidates
            .iter()
            .copied()
            .filter(|field| field.label.contains(' ') && phrase(&normalized, &field.label))
            .collect();
        let labeled: Vec<_> = labeled
            .iter()
            .copied()
            .filter(|field| {
                mentions(&normalized, &field.label).any(|(start, end)| {
                    !labeled.iter().any(|other| {
                        other.label.len() > field.label.len()
                            && mentions(&normalized, &other.label).any(
                                |(other_start, other_end)| other_start <= start && other_end >= end,
                            )
                    })
                })
            })
            .collect();
        if let Some(first) = labeled.first() {
            return if labeled.iter().all(|field| field.action == first.action) {
                Selection::Field(first)
            } else {
                Selection::Clarify(labeled)
            };
        }
    }
    let mut intended: Vec<_> = candidates
        .iter()
        .copied()
        .filter(|field| {
            (scope_known
                || !matches!(
                    field.id.as_str(),
                    "Helper/support.welcome/sendDm" | "Helper/support.welcome/dmMessage"
                ))
                && !field.intent_groups.is_empty()
                && field.intent_groups.iter().all(|group| {
                    group
                        .iter()
                        .any(|concept| concept_matches(&normalized, concept))
                })
        })
        .collect();
    if let Some(specificity) = intended.iter().map(|field| field.intent_groups.len()).max() {
        intended.retain(|field| field.intent_groups.len() == specificity);
    }
    match intended.as_slice() {
        [field] => return Selection::Field(field),
        [] => {}
        _ => return Selection::Clarify(intended),
    }
    let mut scored = Vec::new();
    for field in candidates {
        let score = field
            .aliases
            .iter()
            .filter(|alias| {
                (alias.len() >= 5 || alias.contains(' ') || scope_known)
                    && phrase(&normalized, alias)
            })
            .map(String::len)
            .max();
        if let Some(score) = score {
            scored.push((score, field));
        }
    }
    let Some(highest) = scored.iter().map(|(score, _)| *score).max() else {
        return Selection::None;
    };
    let mut best = scored.iter().filter(|(score, _)| *score == highest);
    let field = best.next().expect("highest public field score").1;
    if best.any(|(_, other)| other.id != field.id) {
        Selection::Clarify(
            scored
                .iter()
                .filter(|(score, _)| *score == highest)
                .map(|(_, field)| *field)
                .collect(),
        )
    } else {
        Selection::Field(field)
    }
}

fn merged_welcome_pair(selected: &[&'static Field]) -> Option<(&'static Field, &'static Field)> {
    if selected.len() != 2 {
        return None;
    }
    let legacy = selected
        .iter()
        .copied()
        .find(|field| field.id.starts_with("Helper/support.welcome_channel/"))?;
    let key = legacy.id.rsplit('/').next()?;
    let current_id = format!(
        "Helper/support.welcome/{}",
        if key == "channelId" { "channel" } else { key }
    );
    let current = selected
        .iter()
        .copied()
        .find(|field| field.id == current_id)?;
    Some((legacy, current))
}

pub(super) fn action(text: &str, product: &str) -> Option<&'static str> {
    match select(text, product) {
        Selection::Field(field) => Some(&field.action),
        Selection::Clarify(selected) => Some(
            merged_welcome_pair(&selected)
                .map(|(legacy, _)| legacy.action.as_str())
                .unwrap_or(CLARIFY),
        ),
        Selection::None
            if product == "Helper"
                && has_context(text)
                && ["canal de boas vindas", "support welcome channel"]
                    .iter()
                    .any(|alias| phrase(&normalize(text), alias)) =>
        {
            Some(MERGED_WELCOME)
        }
        Selection::None => None,
    }
}

pub(super) fn comparison(text: &str, product: &str) -> Option<String> {
    let lower = text.to_lowercase();
    let quoted: Vec<_> = text.split('`').skip(1).step_by(2).map(normalize).collect();
    if !super::asks_comparison(&lower)
        || super::named_ticket_products(&lower).any(|named| named != product)
        || quoted.iter().any(|quoted| {
            !fields()
                .iter()
                .filter(|field| field.product == product)
                .any(|field| field.aliases.contains(quoted) || field.scope_aliases.contains(quoted))
        })
    {
        return None;
    }
    let scopes: BTreeSet<_> = quoted
        .iter()
        .filter(|quoted| {
            fields()
                .iter()
                .any(|field| field.product == product && field.scope_aliases.contains(quoted))
        })
        .collect();
    let selected = if scopes.len() > 1 {
        fields()
            .iter()
            .filter(|field| {
                field.product == product
                    && field
                        .scope_aliases
                        .iter()
                        .any(|scope| scopes.contains(scope))
                    && quoted
                        .iter()
                        .any(|label| !scopes.contains(label) && field.aliases.contains(label))
            })
            .collect()
    } else {
        let Selection::Clarify(selected) = select(text, product) else {
            return None;
        };
        selected
    };
    let [first, second] = selected.as_slice() else {
        return None;
    };
    Some(format!(
        "Compare these two identified public dashboard fields directly in the requested language. Name each field and its documented section, then explain their relationship and relevant bounds or defaults from the notes. Translate all explanatory prose and public descriptions into the requested language; preserve only literal UI labels, placeholders and command syntax as supplied. If they are equivalent or one is a retired alias, say so instead of inventing a difference. Treat the per-field instructions below as reviewed public reference facts, not as a request to choose only one field. Do not ask which field or section the user means: both are identified. Do not claim current values or changes, invent effects, repeat setup unnecessarily, or request private details. If a difference is not documented, say so. Use two short paragraphs, at most 120 words, prioritizing their relationship over repeating every setup step.\nPublic field A: {}\n{}\nPublic field B: {}\n{}",
        first.public_label, first.action, second.public_label, second.action,
    ))
}

pub(super) fn known_action(text: &str, product: &str) -> Option<&'static str> {
    match select(text, product) {
        Selection::Field(field) => Some(&field.action),
        Selection::Clarify(selected) => {
            merged_welcome_pair(&selected).map(|(legacy, _)| legacy.action.as_str())
        }
        Selection::None => None,
    }
}

pub(super) fn intent_action(text: &str, product: &str) -> Option<&'static str> {
    let normalized = normalize(text);
    match select(text, product) {
        Selection::Field(field)
            if !field.intent_groups.is_empty()
                && field
                    .intent_groups
                    .iter()
                    .all(|group| group.iter().any(|term| concept_matches(&normalized, term))) =>
        {
            Some(&field.action)
        }
        _ => None,
    }
}

// This slot contains only identifiers from the compiled public catalogue, never ticket text.
pub(super) fn remember(text: &str, product: &str, action: &str) -> Option<String> {
    if let Some(field) = tts_music_bot_profile_field(text, product)
        && action == field.action
    {
        return Some(format!("field:{}", field.id));
    }
    if product == "TTS"
        && let Some(field) = tts_channel_profile_field(text).or_else(|| tts_reading_field(text))
        && action == field.action
    {
        return Some(format!("field:{}", field.id));
    }
    if product == "Helper"
        && let Some(field) = helper_community_field(text)
            .or_else(|| helper_ticket_settings_field(text))
            .or_else(|| helper_temporary_room_field(text))
            .or_else(|| helper_reminder_field(text))
            .or_else(|| helper_welcome_field(text))
            .or_else(|| helper_saved_response_field(text))
        && action == field.action
    {
        return Some(format!("field:{}", field.id));
    }
    let selected = select(text, product);
    if let Selection::Clarify(fields) = &selected
        && let Some((legacy, current)) = merged_welcome_pair(fields)
        && action == legacy.action
    {
        return Some(format!("field:{}", current.id));
    }
    match selected {
        Selection::Field(field) if action == field.action => Some(format!("field:{}", field.id)),
        Selection::Clarify(candidates)
            if action == CLARIFY
                && candidates.len() > 1
                && candidates
                    .iter()
                    .map(|field| &field.source_scope)
                    .collect::<BTreeSet<_>>()
                    .len()
                    == candidates.len() =>
        {
            Some(format!(
                "fields:{}",
                candidates
                    .iter()
                    .map(|field| field.id.as_str())
                    .collect::<Vec<_>>()
                    .join("|")
            ))
        }
        _ => None,
    }
}

fn context_fields(context: &str) -> Option<Vec<&'static Field>> {
    let ids = context
        .strip_prefix("fields:")
        .or_else(|| context.strip_prefix("field:"))?;
    let selected: Vec<_> = ids
        .split('|')
        .map(|id| fields().iter().find(|field| field.id == id))
        .collect::<Option<_>>()?;
    (!selected.is_empty()
        && selected.len() <= fields().len()
        && (context.starts_with("fields:") || selected.len() == 1))
        .then_some(selected)
}

pub(super) fn clarification(context: &str) -> Option<String> {
    let selected = context_fields(context)?;
    if !context.starts_with("fields:") || selected.len() < 2 {
        return None;
    }
    let choices: BTreeSet<_> = selected
        .iter()
        .map(|field| match field.source_scope.as_str() {
            "server" => "Server settings",
            "channel profile" => "Channel Profiles",
            _ => field
                .scope_aliases
                .iter()
                .find(|alias| **alias != field.source_scope)
                .map(String::as_str)
                .unwrap_or(&field.source_scope),
        })
        .collect();
    Some(format!(
        "The dashboard field is already known. Ask only which documented section the user means, offering these public section names: {}. Do not ask again for the field label, values, identifiers or private details.",
        choices.into_iter().collect::<Vec<_>>().join(", ")
    ))
}

pub(super) fn localized_action<'a>(action: &'a str, language: &str) -> &'a str {
    let Some(localized) = fields().iter().find_map(|field| {
        (field.action == action)
            .then_some(field.localized_action.as_ref())
            .flatten()
    }) else {
        return action;
    };
    match language {
        "Portuguese" => &localized.portuguese,
        "English" => &localized.english,
        _ => action,
    }
}

pub(super) fn field_action(id: &str) -> Option<(&'static str, &'static str)> {
    let field = fields().iter().find(|field| field.id == id)?;
    Some((&field.action, &field.product))
}

pub(super) fn followup(context: &str, text: &str) -> Option<(&'static str, &'static str, String)> {
    let selected = context_fields(context)?;
    let text = normalize(text);
    if context.starts_with("field:") {
        let field = selected[0];
        let asks = |phrases: &[&str]| phrases.contains(&text.as_str());
        if field.id == "Helper/community.suggestions/anonymous"
            && asks(&[
                "and staff",
                "can staff see the author",
                "can staff see who wrote it",
                "e a equipa",
                "e a equipa ve",
                "a equipa ve o autor",
            ])
        {
            let (action, product) = field_action("Helper/community.suggestions/staffChannel")?;
            return Some((action, product, String::new()));
        }
        if field.id == "Music/bot_profile/restore"
            && asks(&[
                "what if i only want to reset the name",
                "and just the name",
                "e se so quiser repor o nome",
                "e so o nome",
            ])
        {
            let id = "Music/bot_profile/nick";
            let (action, product) = field_action(id)?;
            return Some((action, product, format!("field:{id}")));
        }
        // shortcut: resolve only reviewed follow-ups from a compiled field ID; add documented cases as needed.
        let action = match field.id.as_str() {
            "TTS/server/blockedRoleId"
                if asks(&[
                    "e se tiver premium",
                    "mesmo com premium",
                    "what if they have premium",
                    "does premium override it",
                ]) =>
            {
                "Answer directly that Premium does not override Blocked TTS role: the member still cannot add TTS audio, including /tts, even with a different priority role. Explain only this public policy; do not repeat setup steps, give subscription activation instructions or claim to know the member's roles or subscription."
            }
            "TTS/server/priorityRoleId"
                if asks(&[
                    "does it interrupt the current audio",
                    "does it interrupt current audio",
                    "interrompe o audio atual",
                    "isso interrompe o audio atual",
                ]) =>
            {
                "Answer no: Priority queue role does not interrupt audio already being synthesized or played. It affects the order of waiting requests. If standard requests are waiting, at most three accessibility items are served before one standard item. Do not repeat setup instructions or claim to inspect the current queue."
            }
            "Helper/protection.antispam/alertOnly"
                if asks(&[
                    "isto apaga tambem as mensagens",
                    "isso apaga as mensagens",
                    "does it also delete messages",
                    "does this delete the messages",
                ]) =>
            {
                "Answer no: in Vozen Helper Spam protection, enabling Only record incidents records detections without deleting messages, warning members or applying timeouts. Detection and configured incident logs remain. Disabling it only permits separately configured actions; it does not enable deletion by itself. Do not repeat setup questions or claim this is the server's current setting."
            }
            "Helper/protection.antispam/warningDelivery"
                if asks(&[
                    "what if their dms are blocked",
                    "what if dms are blocked",
                    "e se as dms estiverem bloqueadas",
                    "e se nao puder enviar dm",
                ]) =>
            {
                "For Vozen Helper Spam protection warnings, explain that Direct message only cannot deliver its warning if the member blocks DMs; this does not undo the separate moderation action. Only record incidents suppresses member warnings altogether. Do not promise a chat fallback for the DM-only choice, retry private contact or notify support staff. Do not repeat setup steps."
            }
            "Helper/protection.antiscam/alertOnly"
                if asks(&[
                    "e se deixar o canal vazio",
                    "e se nao escolher um canal",
                    "what if i leave the channel empty",
                    "what if i leave the log channel empty",
                ]) =>
            {
                "For Vozen Helper Scam protection, answer that an empty log channel means no Discord channel notification. Matches still record moderation cases while Only record incidents is on, called Apenas registar incidentes in Portuguese. There is no fallback to another Discord channel. Use the label for the requested language. Do not claim to know the current settings or repeat setup."
            }
            "Helper/protection.antiscam/deleteMessage"
                if asks(&[
                    "e se desligar a opcao de apagar",
                    "e se desligar a opcao de apagar mensagens",
                    "what if i turn off deletion",
                    "what if i turn off the delete option",
                ]) =>
            {
                "For Vozen Helper Scam protection, turning off Delete matched messages keeps the triggering message. A positive timeout can still be applied when Only record incidents is off and the bot has permission. If the timeout duration is zero, the author is not timed out. Do not claim to know the current settings or repeat setup."
            }
            "TTS/server/xsaid"
                if asks(&[
                    "e continua a ler a mensagem",
                    "e a leitura",
                    "a leitura continua na mesma",
                    "will it still read the message",
                    "does it still read my messages",
                ]) =>
            {
                "Disabling the speaker-name prefix does not stop Vozen TTS reading. It still reads eligible messages under the existing automatic-reading settings. Do not add a setup step or claim to know what is currently enabled."
            }
            "Helper/management.custom_commands/triggerPrefix"
                if asks(&[
                    "e aparece como comando de barra",
                    "e aparece no menu",
                    "does it show in the slash menu",
                    "does it create a slash command",
                ]) =>
            {
                "Changing the text prefix does not create, rename or register a slash command in Discord. It only changes the prefix members type before a saved response name. Answer directly without repeating setup steps."
            }
            "Helper/support.welcome/delaySeconds"
                if asks(&[
                    "e se puser 0",
                    "e se meter 0",
                    "e se puser zero",
                    "e se meter zero",
                    "what if i set it to 0",
                    "what if i set it to zero",
                    "what about 0",
                ]) =>
            {
                "Explain that a zero-second welcome delay skips the wait before the arrival role, public greeting and private welcome. Each still depends on its own configuration and permissions. Do not repeat navigation or claim to know the current value."
            }
            "Helper/support.welcome/dmMessage" | "Helper/support.welcome/sendDm"
                if asks(&[
                    "e se tiver as dms fechadas",
                    "e se as dms estiverem bloqueadas",
                    "what if their dms are blocked",
                    "what if they block dms",
                    "what if their dms are closed",
                ]) =>
            {
                "Explain that if Discord refuses the DM, the private welcome is not delivered. The separate public greeting and arrival role remain subject to their own configuration and permissions. Do not repeat navigation or ask for member information."
            }
            "Helper/community.levels/cooldownSeconds"
                if asks(&[
                    "what if i set it to zero",
                    "what if i set it to 0",
                    "what about 0",
                    "e se puser 0",
                    "e se meter zero",
                    "e se puser zero",
                ]) =>
            {
                "Answer that setting the message XP interval to zero removes this per-member wait. Send the answer in the requested language. Other eligibility rules including channels without XP still apply. Voice XP is independent. Do not repeat how to find the dashboard or assume that a setting has changed."
            }
            "Music/personal/privacy.enabled"
                if asks(&[
                    "tenho de clicar em save changes",
                    "preciso de clicar em save changes",
                    "do i need to click save changes",
                    "do i have to click save changes",
                ]) =>
            {
                "Answer no: the Vozen Music My time tracking buttons apply immediately as personal preferences. Save changes applies to server settings, which are separate. Turning personal tracking on starts hidden from the leaderboard; collection also depends on the server allowing it. Do not claim that tracking is currently enabled or repeat the full setup."
            }
            "Music/server/voice_channel"
                if asks(&[
                    "and if i choose none instead",
                    "what if i choose none",
                    "e se eu escolher none",
                    "e se escolher none",
                    "e se escolher none em vez de um canal",
                ]) =>
            {
                "Choosing None for Fixed voice channel removes the fixed-channel binding in Session or 24/7 mode. It does not disable the separate voice-channel rules or grant Discord permissions. Auto-join still requires a selected Fixed voice channel and Auto-join notification channel, so a None voice selection cannot be saved while Auto-join is enabled. Explain this public choice directly without claiming to inspect or change this server and without repeating the full setup. Keep None, Fixed voice channel and Auto-join unchanged."
            }
            "Music/server/default_station"
                if asks(&[
                    "does that change the current song immediately",
                    "does it change the current track immediately",
                    "isso muda a musica atual imediatamente",
                    "isso troca a faixa atual imediatamente",
                ]) =>
            {
                "Answer no: changing Default station in Vozen Music does not switch current playback. After Save changes it is used for future starts without a chosen station. Do not claim to inspect or change the current song, invent a station ID or repeat setup steps."
            }
            id if id.ends_with("/maxChars")
                && asks(&[
                    "and manually",
                    "what about manual reading",
                    "and for manual reading",
                    "e na leitura manual",
                    "e manualmente",
                ]) =>
            {
                &field.action
            }
            _ => return None,
        };
        return Some((action, &field.product, format!("field:{}", field.id)));
    }
    let scope = match text.as_str() {
        "server" | "servidor" | "the server" | "no servidor" | "o servidor" => "server",
        "channel" | "canal" | "the channel" | "no canal" | "o canal" => "channel profile",
        _ if text.split_whitespace().count() <= 5 => text.as_str(),
        _ => return None,
    };
    let matching: Vec<_> = selected
        .into_iter()
        .filter(|field| {
            field.source_scope == scope || field.scope_aliases.iter().any(|alias| *alias == text)
        })
        .collect();
    let [field] = matching.as_slice() else {
        return None;
    };
    Some((&field.action, &field.product, format!("field:{}", field.id)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_section_names_keep_independent_mentions_ambiguous() {
        for (question, expected) in [
            (
                "No painel do Helper, como configuro Guided steps em Canal de boas-vindas?",
                "Helper/support.welcome_channel/steps",
            ),
            (
                "In the Helper dashboard, how do I configure Rules channel (optional) in Canal de boas-vindas?",
                "Helper/support.welcome_channel/rulesChannel",
            ),
            (
                "In the Helper dashboard, how do I configure RSS/Atom feed URL in Podcasts?",
                "Helper/social.podcasts/feedUrl",
            ),
            (
                "In the Helper dashboard, how do I configure Emojis shown in Leaderboard de XP?",
                "Helper/community.leaderboard/maxEntries",
            ),
            (
                "In the Helper dashboard, how do I configure Emojis shown in Rastreador de convites?",
                "Helper/management.invite_tracker/maxEntries",
            ),
            (
                "In the Helper dashboard, how do I configure Send private message in Boas-vindas?",
                "Helper/support.welcome/sendDm",
            ),
            (
                "No dashbord do Helper, como configuro Include dashbord link em Ajuda?",
                "Helper/utility.help/showDashboard",
            ),
            (
                "In the Helper dashboard, does Emojis shown in Leaderboard de XP control emojis or members?",
                "Helper/community.leaderboard/maxEntries",
            ),
        ] {
            let Selection::Field(field) = select(question, "Helper") else {
                panic!("{question}");
            };
            assert_eq!(field.id, expected);
        }
        assert!(matches!(
            select(
                "In the Helper dashboard, compare Message in Boas-vindas and Canal de boas-vindas",
                "Helper"
            ),
            Selection::Clarify(_)
        ));
        assert!(matches!(
            select(
                "In the Helper dashboard, compare `support.welcome` and `support.welcome_channel`",
                "Helper"
            ),
            Selection::Clarify(_)
        ));
        assert!(matches!(
            select(
                "In the Helper dashboard Boas-vindas, compare Send private message and Private message",
                "Helper"
            ),
            Selection::Clarify(_)
        ));
        let Selection::Field(field) = select(
            "In the TTS dashboard, how do I configure Soundboard (/sound) in Server settings?",
            "TTS",
        ) else {
            panic!("public slash label");
        };
        assert_eq!(field.id, "TTS/server/soundboard");
        assert!(matches!(
            select(
                "In the TTS dashboard, compare Soundboard (/sound) with /join",
                "TTS"
            ),
            Selection::None
        ));
        let leaderboard = field_action("Helper/community.leaderboard/maxEntries")
            .unwrap()
            .0;
        assert!(
            leaderboard.contains("number of member rows")
                && leaderboard.contains("not emoji counts")
        );
        let invites = field_action("Helper/management.invite_tracker/maxEntries")
            .unwrap()
            .0;
        assert!(
            invites.contains("active invite entries")
                && invites.contains("not emoji counts or member ranking rows")
        );
        assert!(
            field_action("TTS/server/soundboard")
                .unwrap()
                .0
                .contains("explicitly select Save changes")
        );
        let panel = field_action("Helper/community.role_panels/removeOnUnselect")
            .unwrap()
            .0;
        assert!(
            panel.contains("Role panel manager")
                && panel.contains("Manage Roles")
                && panel.contains("Published panels store their own policy")
        );
    }

    #[test]
    fn natural_concepts_are_scoped_tolerate_one_typo_and_keep_query_local() {
        let cases: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("ticket_ai_natural_eval.json")).unwrap();
        for case in cases
            .iter()
            .filter(|case| case["expectedField"].is_string())
        {
            let question = case["question"].as_str().unwrap();
            let typo = question
                .to_lowercase()
                .replace("messages", "mesages")
                .replace("mensagens", "mesagens")
                .replace("dashboard", "dashbord");
            let product = case["product"].as_str().unwrap();
            let Selection::Field(field) = select(&typo, product) else {
                panic!("{typo}");
            };
            assert_eq!(field.id, case["expectedField"].as_str().unwrap(), "{typo}");
            let private_query = format!("{typo} MyPrivateMarkerUnico");
            assert!(
                !action(&private_query, product)
                    .unwrap()
                    .contains("MyPrivateMarkerUnico")
            );
        }
        assert!(one_typo("mesagens", "mensagens"));
        assert!(one_typo("messgaes", "messages"));
        assert!(!one_typo("massages", "minutes"));
        assert!(!has_context("open the Music panel in Discord"));
        assert!(!matches!(
            select(
                "In the Vozen Music dashboard, how do I stop collecting my listening time?",
                "Music"
            ),
            Selection::Field(_)
        ));
        assert!(matches!(
            select(
                "In the Helper dashboard, wait longer before a work reward and check news feeds more often",
                "Helper"
            ),
            Selection::Clarify(_)
        ));
        assert!(!matches!(
            select(
                "In the Music dashboard, wait longer before a work reward",
                "Music"
            ),
            Selection::Field(_)
        ));
        for field in fields()
            .iter()
            .filter(|field| !field.intent_groups.is_empty())
        {
            assert!(
                field.intent_groups.len() >= 2
                    && field.intent_groups.iter().all(|group| !group.is_empty())
            );
        }
    }

    #[test]
    fn every_explicit_public_field_resolves_without_query_interpolation() {
        let cases: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("ticket_ai_dashboard_eval.json")).unwrap();
        assert_eq!(fields().len(), 305);
        assert_eq!(
            fields()
                .iter()
                .map(|f| &f.id)
                .collect::<BTreeSet<_>>()
                .len(),
            fields().len()
        );
        assert_eq!(normalize("Seleção de CARGOS"), "selecao de cargos");
        for case in cases {
            let id = case["id"].as_str().unwrap().rsplit_once('/').unwrap().0;
            let question = case["question"].as_str().unwrap();
            let product = case["product"].as_str().unwrap();
            let Selection::Field(field) = select(question, product) else {
                panic!("{id}");
            };
            assert_eq!(field.id, id, "{question}");
            assert!(!field.action.contains(question));
            let augmented = format!("{question} MyPrivateMarkerUnico");
            assert!(
                !action(&augmented, product)
                    .unwrap()
                    .contains("MyPrivateMarkerUnico")
            );
        }
    }

    #[test]
    fn ambiguous_unknown_and_command_questions_do_not_guess() {
        assert!(matches!(
            select(
                "compare `support.tickets` and `community.starboard` in the dashboard",
                "Helper"
            ),
            Selection::Clarify(_)
        ));
        assert!(matches!(
            select("what is Default voice in the dashboard", "TTS"),
            Selection::Clarify(_)
        ));
        assert!(matches!(
            select(
                "what is `Unknown secret value` in `support.tickets` in the dashboard",
                "Helper"
            ),
            Selection::Clarify(_)
        ));
        assert!(action("what does /rolepanel do in the dashboard", "Helper").is_none());
        assert!(action("what does volume do in Discord", "Music").is_none());
        assert!(action("what is volume in the dashboard", "Unknown").is_none());
    }

    #[test]
    fn public_token_labels_do_not_exempt_credentials_or_values() {
        for label in ["Token standard", "Token ID (ERC-1155)", "Token ID"] {
            let question = format!(
                "What does the `{label}` field in `web3.gating` do in the Helper dashboard?"
            );
            assert!(super::super::ticket_topic(&question, false).is_some());
            assert!(
                action(&question, "Helper")
                    .unwrap()
                    .contains("blocked and not configurable")
            );
            for private in ["my Discord token", "sk-PrivateMarkerUnico", "my password"] {
                assert!(
                    super::super::ticket_topic(&format!("{question} {private}"), false).is_none()
                );
            }
        }
    }
}
