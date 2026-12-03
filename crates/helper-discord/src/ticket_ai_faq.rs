// Facts reviewed against the pinned public sources in the deployment guide.
// Append entries only. Their positions identify answered topics in existing tickets.
// Helper and Music: https://github.com/Vozen-Team/vozen-org/tree/cd1e97a6709376269bb9fa9b19904133737ae2cb/site
pub(super) const TTS_LANGUAGE: &str = "With Manage Server, use /config language locale:pt to set the Vozen TTS replies to Portuguese in this server. Include a separate sentence about selecting the spoken voice: use /voice browse with locale, then /voice set with model. Keep the command names verbatim.";

// Public sources: https://vozen.org/giveaway-rules
// https://github.com/Vozen-Team/Vozen_TTS/blob/e272ed4826c65439328be03039eaebe15b98567a/crates/vozen-runtime/src/giveaway_bot.rs
pub(super) const VOZEN_GIVEAWAY_ENTRY: &str = "Explain entries for an official Vozen Support giveaway. No purchase or top.gg account is needed to use Enter for free. Enter for free and a confirmed Vote for TTS during that giveaway count toward the same single entry, even if the person does both. A confirmed Vote for Music can add one entry only when that button is offered, so the maximum is two entries in that case, otherwise one. A Helper vote, repeat votes and a Plus or Premium subscription give no extra entries. Clicking a vote link does not itself confirm a vote. Keep Enter for free, Vote for TTS and Vote for Music verbatim. In Portuguese, call the giveaway sorteio. Do not claim a giveaway is active or check the person's entries.";
pub(super) const VOZEN_GIVEAWAY_CLAIM: &str = "For an official Vozen Support giveaway prize, follow the winner notice. Check the DM from Vozen Giveaways and use Activate prize while still a member of Vozen Support. If Discord blocks the DM, use Claim prize on the ended giveaway card. The card gives the claim deadline, between 1 hour and 7 days. If the result says Prize reserved, the prize starts when an existing paid subscription of the same type ends. Keep Vozen Giveaways, Activate prize, Claim prize and Prize reserved verbatim. In Portuguese, use sorteio and prémio for the general terms. Do not claim the person won or has a particular plan, request the DM contents or suggest a payment.";
pub(super) const VOZEN_GIVEAWAY_CLAIM_DEADLINE: &str = "Answer the claim deadline first: the exact time is shown on the ended official Vozen Support giveaway card, and the published range is 1 hour to 7 days. Include both ends of that range. After the deadline, an unclaimed prize is lost and Vozen may draw a replacement winner. Do not guess the deadline for the person's card or ask for an ID, screenshot or DM.";
pub(super) const VOZEN_GIVEAWAY_RULES: &str = "Open the footer of the public Vozen website and choose Giveaway rules in English or Regras dos sorteios in Portuguese. The rules cover giveaways run by the Vozen Giveaways app in Vozen Support. Giveaways made by server staff with Vozen Helper are organised by that server. Give the navigation and the scope. Do not interpret legal rights, determine personal eligibility or include a link.";
pub(super) const VOZEN_GIVEAWAY_ELIGIBILITY: &str = "Start with the three general eligibility requirements for official Vozen giveaways: you must belong to Vozen Support when the winners are drawn, meet Discord's applicable minimum age, and get parent or guardian permission if under 18. State all three requirements. Then point to the Giveaway rules footer page, called Regras dos sorteios in Portuguese, for further exclusions and geographic limits. The human support team can review individual eligibility. Do not request age, location, identity or account details, give legal advice, or decide whether this person is eligible.";
pub(super) const VOZEN_GIVEAWAY_PRIZES: &str = "For an official Vozen Support giveaway, the card shows the start and end, the prize and the number of winners. A giveaway lasts at most 90 days. The published prizes are Vozen Plus or Vozen Premium for 3 or 8 servers, for 30 or 365 days. The rules specify 1 to 10 winners, drawn at random from eligible entries, with no person winning twice in the same giveaway. Prizes are not cash or transferable. Answer the specific question using these facts. Do not claim to know an individual giveaway card or the result.";
pub(super) const VOZEN_GIVEAWAY_REVIEW: &str = "Say that the assistant cannot verify the person's giveaway entry, eligibility or prize status, and that the human support team can check in this ticket. Do not claim to have checked their account and do not request account IDs, links, screenshots, direct messages or payment details.";

pub(super) const HELPER: &[(&[&str], &str)] = &[
    (
        &[
            "set up",
            "setup",
            "get started",
            "install",
            "invite",
            "configurar",
            "instalar",
            "convidar",
        ],
        super::commands::HELPER_SETUP,
    ),
    (
        &["ticket", "bilhete"],
        HELPER_TICKET_DASHBOARD,
    ),
    (
        &["dashboard", "painel", "panel", "tableau de bord"],
        "Open the Helper dashboard and select your server. It can configure moderation, tickets, roles, events and automations. If the server is missing or the dashboard fails, ask whether the issue is signing in, selecting a server, or opening a specific module. Ask for no private details.",
    ),
    (
        &["permission", "administrator", "permiss", "administrador"],
        "Helper's base invite uses limited permissions and does not require Administrator. The dashboard explains extra permissions needed by individual modules.",
    ),
    (
        &["spam", "raid", "scam", "protection", "proteção"],
        "Explain the documented Helper protection features: anti-spam, anti-raid and join protection, with moderation and logs. Point to the relevant module in the Helper dashboard for configuration.",
    ),
    (
        &[
            "welcome",
            "boas-vindas",
            "roles",
            "cargos",
            "xp",
            "levels",
            "níveis",
        ],
        "Explain that Helper supports welcome messages, roles, XP and activity tools. Choose the server in the Helper dashboard and configure the relevant module.",
    ),
    (
        &[
            "events",
            "eventos",
            "poll",
            "sondagem",
            "reminder",
            "lembrete",
            "suggestion",
            "sugest",
        ],
        "Explain that Helper supports events, polls, reminders and suggestions. Choose the server in the Helper dashboard and configure the relevant module.",
    ),
    (
        &["premium", "plus", "licen"],
        "Helper's core tools are free. Vozen Premium adds capacity for panels and workflows and longer history. Vozen Plus does not upgrade Helper. Avoid pricing and account-specific claims.",
    ),
    (
        &[],
        "Explain what Vozen Helper does: Discord moderation and protection, private tickets, roles and levels, welcome messages, events, auto replies and automation. Other public features include polls, suggestions, reminders, giveaways, starboard, temporary voice channels and community rewards. Use /modules to see enabled modules or /dashboard to configure them.",
    ),
];

pub(super) const MUSIC_PUBLIC_PLAN_OVERVIEW: &str = "Answer the question with the public Vozen plan comparison for Music. Free provides curated stations, the shared Discord player and private likes. Personal Vozen Plus follows the subscriber's Discord account across servers and lists track skipping, no Free daily cap on station changes, a shorter wait between changes and better audio quality. Vozen Premium is shared across members of the selected servers and adds My Station, a fixed voice channel and shared call-volume controls, as well as playback perks and better audio quality. Explain both scopes and give at least one concrete benefit of each plan. Present the benefits as the public preview and explain that skip rules and configured plan checks affect access. For account status direct them to Your account on Vozen.org. Do not infer the user's plan, quote prices, or claim checkout is available.";

pub(super) const MUSIC: &[(&[&str], &str)] = &[
    (
        &[
            "set up",
            "setup",
            "start",
            "install",
            "invite",
            "configurar",
            "instalar",
            "começar",
            "convidar",
            "/play",
        ],
        "To start Vozen Music, use Add to Discord on the public Vozen Music page, join a Discord voice channel, run /play without options or use its optional station option to pick a curated station, and use /panel in the same call as Music to post the player in the voice channel's chat.",
    ),
    (
        &[
            "panel", "player", "painel", "pause", "pausar", "repeat", "repetir", "leave", "stop",
            "parar",
        ],
        "Join the same voice channel as Vozen Music and use /panel to post the shared player in that voice channel's chat. Its controls let you pause, repeat or leave the call.",
    ),
    (
        &[
            "switch",
            "/station",
            "change station",
            "mudar de estação",
            "trocar de estação",
            "mudo de estação",
            "troco de estação",
        ],
        "Use /station and select the new station in the required station option to switch Vozen Music stations. The curated stations and shared player can be used for free.",
    ),
    (
        &[
            "like a track",
            "like this track",
            "likes",
            "heart",
            "gosto",
            "coração",
        ],
        "While in the same voice channel as Vozen Music, open the player or run /nowplaying. Press the heart to like the current recording and press it again on the same recording to remove the like. Only you see the confirmation.",
    ),
    (
        &["dashboard", "tableau de bord"],
        "Ask whether the user means the Vozen Music website preview or the Discord player. To open the shared player inside Discord use /panel.",
    ),
    (
        &[
            "premium",
            "plus",
            "skip",
            "volume",
            "fixed",
            "fixo",
            "fixar o canal de voz",
            "my station",
            "server station",
            "estação do servidor",
            "quality",
            "qualidade",
        ],
        MUSIC_PUBLIC_PLAN_OVERVIEW,
    ),
    (
        &["youtube", "spotify", "playlist", "custom song", "link"],
        "The public Vozen Music guide describes curated stations and /play to pick a station. Do not claim support for playing external songs or playlists. Ask which station feature the user wants if that would help.",
    ),
    (
        &[],
        "Explain what Vozen Music does: members listen together to curated stations in a Discord voice channel. Join a voice channel, use /play to choose a station, /station to switch, or /panel to post shared controls in the voice chat while in the same call as Music.",
    ),
];

pub(super) const FAQ: &[(&str, &[&str], &str)] = &[
    (
        "greeting language",
        &[
            "idioma da saudação",
            "idioma da saudacao",
            "língua da saudação",
            "lingua da saudacao",
            "greeting language",
        ],
        super::commands::TTS_GREETING_LANGUAGE,
    ),
    (
        "detection",
        &[
            "voice detection",
            "language detection",
            "detetar o idioma",
            "detectar o idioma",
            "deteção automática",
            "detecção automática",
            "deteccao automatica",
            "detect language",
            "détection automatique",
            "várias línguas",
        ],
        super::commands::TTS_VOICE_DETECTION,
    ),
    (
        "language",
        &[
            "língua", "lingua", "idioma", "language", "langue", "sprache", "lingua",
        ],
        "Distinguish the uses briefly. For Vozen TTS interface messages, someone with Manage Server can use /config language locale:pt for Portuguese. For a spoken voice, use /voice browse with locale and /voice set with model. For Vozen Helper messages, someone with Manage Server uses /language locale:pt for Portuguese. Use these exact examples.",
    ),
    (
        "auto-join",
        &[
            "auto-join",
            "autojoin",
            "join automatically",
            "entrar automaticamente",
            "entrar sozinho",
            "entra sozinho",
            "se juntar automaticamente",
            "rejoindre automatiquement",
        ],
        super::commands::TTS_AUTO_JOIN,
    ),
    (
        "auto-read",
        &[
            "auto-read",
            "autoread",
            "leitura automática",
            "leitura automatica",
            "lê automaticamente",
            "ler automaticamente",
            "não lê as mensagens",
            "nao le as mensagens",
            "tts channel",
            "canal de tts",
            "canal de texto",
        ],
        super::commands::TTS_AUTO_READ,
    ),
    (
        "translation",
        &["traduz", "traduç", "traduc", "translat"],
        super::commands::TTS_TRANSLATION_GUIDANCE,
    ),
    (
        "transcription",
        &[
            "transcri",
            "transcrev",
            "speech to text",
            "speech-to-text",
            "voz para texto",
        ],
        "Use /transcribe start for live call transcription with Manage Server or Administrator and personal Vozen Plus or active server Premium. Speakers need their own eligible access and consent in that server. /transcribe stop ends the session. /transcribe revoke withdraws your own saved consent in that server.",
    ),
    (
        "audio file",
        &[
            "tts-file",
            "ficheiro de áudio",
            "ficheiro audio",
            "ficheiro de audio",
            "arquivo de áudio",
            "arquivo de audio",
            "download audio",
            "audio file",
            "mp3",
            "fichier audio",
        ],
        "Use /tts-file text to create a private audio file from short text. The command does not join a call.",
    ),
    (
        "queue",
        &[
            "fila",
            "queue",
            "playlist",
            "file d’attente",
            "file d'attente",
        ],
        "Use /queue show to view the queue and /queue remove id to remove your own item. /queue skip, clear, pause and resume require Manage Server. /shut-up stops speech and clears the whole queue.",
    ),
    (
        "stop speech",
        &[
            "calar",
            "parar de falar",
            "parar a leitura",
            "stop speaking",
            "stop talking",
            "shut-up",
        ],
        super::commands::TTS_STOP_PLAYBACK,
    ),
    (
        "pronunciation",
        &[
            "pronúncia",
            "pronuncia",
            "pronunciar",
            "pronunciation",
            "prononcer",
        ],
        "Use /pronunciation add with term and say to teach Vozen how to say a word in your own messages. /pronunciation list shows entries and /pronunciation remove term removes one.",
    ),
    (
        "voice effects",
        &[
            "efeito de voz",
            "efeitos de voz",
            "voice effect",
            "remove the effect from my voice",
            "tirar o efeito da minha voz",
            "voltar à voz normal",
            "voltar a voz normal",
            "voz de robô",
            "voz de robo",
            "robot voice",
            "eco na voz",
        ],
        super::commands::TTS_VOICE_EFFECT,
    ),
    (
        "personal reading",
        &[
            "opt-out",
            "opt-in",
            "não quero que leia",
            "nao quero que leia",
            "não quero ser lido",
            "não leia as minhas",
            "stop reading my",
            "read my messages again",
        ],
        "Use /voice opt-out to stop automatic reading of your messages. Use /voice opt-in to turn it back on.",
    ),
    (
        "server voice",
        &[
            "voz padrão do servidor",
            "voz padrao do servidor",
            "voz por defeito do servidor",
            "server default voice",
            "default voice for the server",
            "voz predeterminada del servidor",
        ],
        "A server admin can use /config default-voice model to choose the fallback voice for members without a personal voice.",
    ),
    (
        "voice",
        &[
            "mudo a voz",
            "mudar a voz",
            "troco a voz",
            "trocar a voz",
            "escolher uma voz",
            "escolho uma voz",
            "vozes",
            "change voice",
            "change my voice",
            "choose a voice",
            "different voice",
            "changer de voix",
            "cambiar la voz",
            "voice browse",
            "voice config",
        ],
        "Use /voice browse to find a model (optional locale), /voice preview to listen, and /voice set model to select it. /voice config opens a panel. /voice reset restores the default.",
    ),
    (
        "premium",
        &["premium", "licença", "licenca", "licence", "license"],
        "Use /premium info for status and available benefits. /premium activate uses an available licence on this server and requires Manage Server. /premium deactivate frees the server's licence. Do not discuss prices or account-specific status.",
    ),
    (
        "invite",
        &[
            "convidar",
            "adicionar o vozen",
            "adiciono o vozen",
            "adicionar o bot",
            "adiciono o bot",
            "invite",
            "add vozen",
            "add the bot",
        ],
        "Use /invite to get the link to add Vozen to a server. Once added, a server admin can use /setup.",
    ),
    (
        "soundboard",
        &[
            "soundboard",
            "sound clip",
            "efeitos sonoros",
            "sons na call",
        ],
        super::commands::TTS_SOUNDBOARD,
    ),
    (
        "help",
        &[
            "lista de comandos",
            "quais são os comandos",
            "quais sao os comandos",
            "command list",
            "list of commands",
            "/help",
            "commandes",
        ],
        "Use /help to see the Vozen TTS command list.",
    ),
    (
        "config status",
        &[
            "configuração atual",
            "configuracao atual",
            "definições atuais",
            "current settings",
            "current configuration",
        ],
        "A server admin can use /config show to inspect the server configuration.",
    ),
    (
        "website",
        &[
            "site do vozen",
            "página do vozen",
            "pagina do vozen",
            "vozen website",
            "vozen.org",
            "vozen site",
        ],
        "Say that the public Vozen website is called Vozen.org. The website and Discord bots are separate. For Discord commands use /help. Do not give a link.",
    ),
    (
        "helper",
        &[
            "vozen helper",
            "moderação",
            "moderacao",
            "moderation",
            "sticky roles",
        ],
        "Explain that Vozen Helper is the separate Discord moderation bot. Its public README lists logging, anti-scam and sticky roles. Vozen TTS is the bot that reads messages aloud. Do not give internal settings or instructions for taking moderation actions.",
    ),
];
pub(super) const HELPER_TICKET_DASHBOARD: &str = "On Vozen.org open Your account, select Manage Vozen Helper and choose your server. In the dashboard open Features, find Tickets and choose Configure. Set the panel channel, private ticket category and support team. The editor saves changes automatically; when Tickets is enabled, saving the configuration publishes or updates the real Discord panel. Simulate configuration checks the current setup without posting a panel. Members click Open ticket on the published panel to open a private ticket.";

pub(super) const MUSIC_MY_STATION: &str = "The public Vozen plan comparison lists My Station and the fixed voice channel under server Premium. Do not infer the user's plan from access to a control. State explicitly that My Station does not accept uploads, playlists from external services, or external links. It picks instrumental tracks from Vozen Music's approved catalogue using the ratings of people in the call, with no fixed tracklist. To influence future picks use /like or /dislike; manage ratings with /library.";


pub(super) const MUSIC_LOCK_RATINGS: &str = "Ordinary listeners can still use /like, /dislike and /nowplaying when Lock the player is on, during an active session, if they are in the same voice channel as Music and satisfy channel restrictions. Lock the player does not make these rating and read-only commands DJ-only. It restricts playback controls and does not stop or pause the song. Access requires the same voice call; it is not remote access.";

pub(super) const MUSIC_DJ_ROLE_ASSIGNMENT: &str = "Explain both facts explicitly: enabling DJ-only controls does not grant or assign Discord roles to anyone. A manager selects DJ roles in the Music dashboard and assigns the intended Discord roles separately in Discord. The setting only checks which roles a member already holds.";

pub(super) const MUSIC_MANAGER_SAME_CALL: &str = "The same-call requirement applies to server managers too. They remain eligible when DJ-only controls is on, but must join the same voice channel as Music to pause or otherwise control it. Manager status does not allow remote pause or stop.";
pub(super) const MUSIC_DJ_CAN_PAUSE: &str = "The Discord role name DJ alone does not grant playback access. If either DJ-only controls or Lock the player is on, a member needs a role selected under DJ roles or must be a server manager. Both still need to be in the same voice channel as Music, use an allowed channel and have an active station. Then use /pause without options. A role selected here does not grant dashboard access. Keep DJ roles and /pause unchanged. Do not claim that their role or channel is configured.";

pub(super) const TTS_PRIORITY_ROLE_PERMISSION: &str = "Answer the permission question directly: changing or clearing the TTS priority-role policy requires Manage Server. Manage Roles alone is not enough. With the required permission use /config priority-role and its optional role option to choose a role, or no option to clear the assignment. This changes TTS policy, not Discord role membership. Keep Manage Server, Manage Roles, /config priority-role and role unchanged. Do not add a command placeholder or claim the caller's permissions.";

pub(super) const HELPER_PANEL_QUOTAS: &str = "In a Free Helper server there is 1 ticket panel and up to 3 role panels. A server with active Vozen Premium can have up to 10 ticket panels and 25 role panels. Personal Vozen Plus does not increase either server quota. These are counts of published panels, separate from open tickets per member. Do not claim to know the current plan or remaining capacity.";
pub(super) const HELPER_TICKET_PANEL_QUOTA: &str = "Start with the plan limit. A Free Vozen Helper server has 1 ticket panel. Personal Vozen Plus does not increase that quota. A second published panel needs available capacity in an active server Vozen Premium plan, which allows up to 10 panels. Use the digits 1 and 10 and state explicitly that personal Plus does not increase the quota. These are counts of published panels, separate from open tickets per member. Do not claim to know the current plan.";
pub(super) const HELPER_TICKET_PANEL_EDIT_AT_QUOTA: &str = "Yes, an existing panel can still be edited at the quota, as long as that panel still exists in the same channel. In the Helper dashboard open the Tickets configuration, keep the same panel channel, and edit its title or description to update the existing panel. Preserve the field labels Panel channel, Title and Description in English. The quota for new panels is 1 ticket panel on Free and 10 with active server Premium. The user asked about editing, so put that first. Do not ask them to delete a panel or claim to have checked it.";
pub(super) const HELPER_TICKET_PANEL_EDIT_AT_QUOTA_PT: &str = "Começa por dizer que pode editar o painel existente mesmo com a quota atingida, se a mensagem ainda existir no mesmo canal. Na configuração de Tickets do Vozen Helper, mantém o Canal do painel e altera Título ou Descrição para atualizar o painel existente. Usa os nomes Canal do painel, Título e Descrição tal como aparecem no dashboard. A quota de novos painéis é 1 no Free e 10 com Vozen Premium ativo no servidor. Responde sobre editar e não peças para apagar o painel.";
pub(super) const HELPER_ROLE_PANEL_QUOTA: &str = "Personal Vozen Plus does not raise the role-panel quota. A Free Helper server can have up to 3 published role panels. A fourth needs capacity in a server with active Vozen Premium, which allows up to 25. Explicitly mention Plus and use the digits 3 and 25. These are counts of published panels, separate from the roles a member can select. Do not claim to know the current plan.";
