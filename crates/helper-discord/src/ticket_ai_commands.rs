// Public commands from the pinned GitHub sources in PRIVATE-TICKET-ASSISTANT.md.

pub(super) const MUSIC_VOLUME_READ: &str = "To check the shared playback level, keep a station active, join the same voice channel as Vozen Music and use /volume without options from an allowed channel. This read does not change the level or require Premium. If DJ-only controls or Lock the player is enabled, /volume still requires a configured DJ role or server management permission (Manage Server, Administrator or server ownership). Answer the question first, without a volume-changing example.";
pub(super) const MUSIC_VOLUME_TRACK: &str = "Explain that /nowplaying shows the current track and does not use the DJ-only control check. To read the volume, use /volume without options while a station is active in the same voice channel and use an allowed command channel. Reading the volume does not require Premium. If DJ-only controls or Lock the player is enabled, /volume still requires a configured DJ role or server management permission (Manage Server, Administrator or server ownership). Seeing the track does not imply access to /volume. Give no volume-changing example.";
pub(super) const MUSIC_VOLUME_PLAN: &str = "Answer both parts of the Vozen Music plan and volume question. With a station active, join the same voice channel as Music and run /volume without options. This only reads the current shared level and is available without Premium. If DJ-only controls or Lock the player is enabled, /volume still requires a configured DJ role or server management permission (Manage Server, Administrator or server ownership). Answer the read requirement first and discuss the plan for changing the level only if relevant. Begin the plan sentence with the exact phrase According to the public Vozen plan comparison, in English or Segundo a tabela pública de planos do Vozen, in Portuguese. In that sentence say the table lists shared call volume changes as a server Vozen Premium benefit and does not include that benefit in personal Vozen Plus. Add that the table does not confirm what is active on their server. Where plan checks are configured, this shared change requires server Premium. Without a configured plan check, the public implementation permits shared volume changes subject to the same-call and control permissions. A shared volume change affects everyone in the call and its level is saved for future sessions using shared controls. Keep /volume verbatim. Do not infer the current account or server plan from the control, recommend a purchase, or give an example that changes the level.";
pub(super) const MUSIC_AUTOJOIN_PLAN: &str = "Distinguish the Vozen Music radio modes first. Auto-join starts a station when someone enters the selected voice channel; it requires Manage Server, Fixed voice channel and a separate Auto-join notification channel of text type. Begin the plan sentence with the exact phrase According to the public Vozen plan comparison, in English or Segundo a tabela pública de planos do Vozen, in Portuguese. In that sentence say Fixed voice channel is listed under server Vozen Premium, so this Auto-join setup is outside the published Free and personal Plus benefits. Add that the table does not confirm what is active on their server. 24/7 keeps an already active station connected when its call empties; it does not start an idle station on entry. The public Music rules can require a current vote to switch to 24/7 on Free when that check applies. Do not infer this server or account's entitlements or votes. Use these facts to explain the difference without presenting an unrelated setup walkthrough or telling the user to buy anything.";
pub(super) const TTS_VOICE_ENGINES: &str = "Answer the exact Vozen TTS voice-engine question first. In /voice set, select the required model first; the optional engine autocomplete suggests only engines compatible with that model. Default (Google TTS) is compatible with every offered model. Piper is unavailable for Google-only models. Kokoro requires both a compatible model and personal Vozen Plus or server Premium to save, so being eligible does not make it appear for an incompatible model. The suggestions reflect compatibility and do not prove entitlement. If engine is omitted, /voice set keeps the saved engine if compatible, otherwise falls back to Default (Google TTS). The entitlement check still applies when keeping Kokoro. An explicitly selected incompatible engine is rejected instead of silently changing it. Keep /voice set, model, engine, and Default (Google TTS) verbatim. Do not infer the questioner's plan or recommend a purchase.";
pub(super) const TTS_VOICE_EFFECT: &str = "Use /voice effect with the required effect option. /voice effect effect:robot applies Robot and /voice effect effect:none restores normal playback. An effect applies to your own messages in this server. Robot and Echo are free. Personal Vozen Plus or server Premium unlocks the six effects marked with a diamond. Keep effect and the example values verbatim.";
pub(super) const HELPER_LANGUAGE: &str = "In Vozen Helper, state that Manage Server is required. Run /language without options to see the Helper message language for this server. Use the optional locale choice to change it. For Portuguese, use exactly /language locale:pt. This changes Helper messages only.";
pub(super) const HELPER_SETUP: &str = "To set up Vozen Helper, choose Add to Discord on its product page if needed. With Manage Server, run exactly /setup support:true to enable Support. In this example, support is the option name and true is its value. The other optional boolean flags are security, events, community, automate and insights. Keep these six literal option names unchanged. Then use /permissions and /dashboard, select the server and open Features to configure the enabled tools. The base invite does not require Administrator.";
pub(super) const TTS_VOICE_DETECTION: &str = "Use /voice detection active:true to let Vozen TTS choose a voice for the detected language of your messages in this server. It speaks the original words. Use /voice detection active:false to return to a fixed voice. Automatic detection is off by default. Keep both commands and their options verbatim.";
pub(super) const TTS_TRANSLATION_GUIDANCE: &str = "Include these three exact commands in a short reply: /translate text for private written translation, /translate status for someone with Manage Server to check the provider and automatic channel mappings, and /translate speak-language to save the spoken translation preference. The current speech pipeline does not use that preference, so playback is not translated by it. Automatic written translation runs between configured channels. Written translation needs a configured provider.";
pub(super) const TTS_TRANSLATION_TEXT_AND_PREVIEW: &str = "Start by answering the distinction: /translate text and /translate preview both translate one text privately and use the same configured provider. When no provider is configured, current Vozen TTS reports that translation is temporarily unavailable because no provider is configured in both commands. Older versions could describe a missing provider in preview as translation is disabled. The automatic translation toggle is separate. Both can work even with that toggle off and neither needs a voice call. Ask someone with Manage Server to use /translate status without options and check Provider first. /translate preview also requires Manage Server. Keep all three command names exact. Do not claim to have checked the server or suggest a locale or channel mapping can configure a provider.";
pub(super) const TTS_TRANSLATION_PREVIEW: &str = "/translate preview: Preview a translation without posting it (Manage Server). Both text (up to 1000 characters) and locale (for example en or pt) are required. Keep text and locale verbatim. It needs a configured translation provider and works outside a voice call even if automatic translation is off. Do not claim to have checked the server.";
pub(super) const TTS_TRANSLATION_PREVIEW_ARGUMENTS: &str = "Compare the two commands in two short sentences. For `/translate preview`, both `text` (up to 1000 characters) and `locale` are required. For `/translate text`, `text` is required and `locale` is optional. Use only these two exact command names in backticks, with no slash command examples or abbreviations. Both replies are private and need a configured provider. Neither requires a voice call or automatic translation to be on. Only `/translate preview` requires Manage Server.";
pub(super) const TTS_TRANSLATION_STATUS: &str = "In Vozen TTS, ask someone with Manage Server to run /translate status without options. The reply shows whether automatic translation is on, the provider, the number of channel mappings and the rolling 30-day character limit. If Provider says not configured, translation needs an available provider; changing a locale or channel mapping does not configure one. In that case ask Vozen Support to check availability. Do not claim to know the state or quota of this server or user.";
pub(super) const TTS_GREETING_LANGUAGE: &str = "With Manage Server, use /config greet-language and choose a language from the required language option, for example Português or English. Spell the field name exactly as language, even in a translated reply. This changes the spoken greeting in voice, separately from /config language. Use /config show to check Greet on join.";
pub(super) const TTS_SOUNDBOARD: &str = "Use Vozen TTS /sound without options to list the clips while the soundboard is enabled. To play a clip, join a voice channel, use /join to bring Vozen into the same channel, and choose Ding in the optional name field, for example /sound name:ding. If the soundboard is off, someone with Manage Server can enable it with /config soundboard active:true.";
pub(super) const TTS_AUTO_JOIN: &str = "With Manage Server, use /config auto-join active:true so Vozen TTS can join the author's voice channel when the author types in the configured TTS channel while already in voice. Use /config show to check Auto-join and the configured text channel. /config auto-join active:false disables automatic joining; /join is the manual option.";
pub(super) const TTS_AUTO_READ: &str = "With Manage Server, run /setup without options and select a text channel in the wizard, or set it with the channel option of /config tts-channel. Use /config auto-read active:true to read that text channel automatically and /config auto-read active:false to stop that automatic reading. Join a voice channel when testing. The voice channel's text chat and explicit requests are separate. Use /config show to check Auto-read and TTS channel.";
pub(super) const TTS_READ_CHANNEL_TROUBLESHOOTING: &str = "Explain how to diagnose Vozen TTS when the text channel is not read or appears as unknown. Someone with Manage Server can use /config show to check the TTS channel and Auto-read. If the channel is missing, unknown or wrong, use /config tts-channel and select the intended text channel in the channel option. Check that Vozen can view it. If Auto-read is off and they want passive reading, use /config auto-read active:true. Join the same voice channel as the bot and type in the configured text channel. Try /tts with the text option to test playback separately. Do not claim to know why the old channel is unavailable or to have changed a setting.";
pub(super) const TTS_STOP_PLAYBACK: &str = "Use Vozen TTS /shut-up without options to stop playback immediately and clear the entire queue while keeping Vozen connected. For a temporary pause, use /queue pause with Manage Server while in the same voice channel as Vozen TTS. Use /leave to disconnect.";

pub(super) const HELPER: &[(&str, &str)] = &[
    (
        "/ping",
        "Tell the user to run Vozen Helper /ping without options in the affected Discord server. If it replies Pong, that confirms it responded to this command in that server. The Pong reply contains no numeric latency value. Do not claim the bot is currently online or that any particular module works.",
    ),
    (
        "/language",
        HELPER_LANGUAGE,
    ),
    ("/help", "Use Vozen Helper /help with no options to see the module groups when Help is enabled. With the default settings it points to /modules to see what is enabled and /dashboard to open the configuration panel. The Help dashboard toggles control whether those command hints appear. If disabled, ask a server manager to enable Help in the Helper dashboard or use /modules to see what is enabled."),
    (
        "/setup",
        HELPER_SETUP,
    ),
    (
        "/modules",
        "Run Vozen Helper /modules without options to see which modules are enabled or disabled in this server. The reply is private and read-only. It reports settings and does not test whether an individual feature works.",
    ),
    (
        "/status",
        "Use Vozen Helper /status without options in the affected server. It privately shows whether initial setup is complete or pending and which optional modules are enabled. It is read-only. If a module is missing, check /modules and ask someone with Manage Server to review the relevant feature in the Helper dashboard. Do not make other claims about permissions or current setup.",
    ),
    (
        "/dashboard",
        "Run Vozen Helper /dashboard without options in Discord and open its dashboard link. You can also open Your account on Vozen.org and choose Manage Vozen Helper. If sign-in is required, use Log in with Discord. Select the server you can manage with Helper installed, then open Features and the module you need. This command only opens the dashboard; it does not configure modules. Keep /dashboard, Log in with Discord and Features verbatim.",
    ),
    (
        "/plan",
        "Use Vozen Helper /plan without options in the affected server. Its private reply shows the plan and server allowance when the entitlement service is available. The command is read-only and does not change the subscription. Do not guess the user's plan or server allowance. If Helper cannot check the plan, direct them to Your account on Vozen.org with the correct Discord account.",
    ),
    (
        "/privacy",
        "In Vozen Helper, /privacy data requests a private export for the current server. /privacy erase immediately erases voluntary data when allowed and retains moderation records. Use data for a copy. Use erase only if you want to delete the voluntary data, since there is no confirmation step. Server privacy settings can disable either action.",
    ),
    (
        "/privacy data",
        "Use /privacy data in the relevant Vozen Helper server for a copy of your data there. If the server allows exports, Vozen Helper sends my-vozen-data.json by Discord DM. Keep the filename and command verbatim. If you are unable to receive the DM, check that direct messages are allowed and retry. Do not ask for the file or its contents.",
    ),
    (
        "/privacy erase",
        "Explain that in Vozen Helper /privacy erase immediately deletes voluntary data for the current server when erasure is enabled. The command has no confirmation step. Moderation records, infractions and quarantine records are kept for audit. Use /privacy data for a copy before deciding. Do not claim any data was deleted.",
    ),
    (
        "/permissions",
        "Run Vozen Helper /permissions without options for its Permission Passport. It lists base permissions such as View Channels and Send Messages, and optional permissions by module. To diagnose a failure, first check whether the module is enabled with /modules, then compare its requirements in the Helper dashboard with the bot's actual permissions in the affected Discord channel and any role hierarchy. The Passport lists requirements and does not check what Discord actually granted. Keep /permissions and /modules verbatim.",
    ),
    (
        "/cases",
        "Give two short sentences. First, in Vozen Helper, run /cases without options to privately view recent moderation cases in the current server with Timeout Members (MODERATE_MEMBERS). Second, use /modlogs with the required user option for one member's history. Keep user verbatim. Do not ask the user to paste case contents.",
    ),
    (
        "/modlogs",
        "In Vozen Helper, run /modlogs and select the member in the required user option to view that member's moderation history privately for the current server. A no-cases reply means there are no saved cases for that member in this server. Keep the option name user as written in every language. The invoking member needs Discord's Timeout Members permission (MODERATE_MEMBERS). If the bot says Moderation is disabled, a server administrator can enable the Moderation module in the Helper dashboard before retrying.",
    ),
    (
        "/warn",
        "In Vozen Helper, /warn records a warning as a moderation case in the current server. It requires the Moderation module and Discord Timeout Members permission (MODERATE_MEMBERS). Select the member in the required user option. In the same sentence, say the reason option is optional in the Discord form and may be mandatory under the server policy. Include that /warn records a moderation case and preserve the exact option names user and reason.",
    ),
    (
        "/violation",
        "Use Vozen Helper /violation to record a rule violation in a moderation case, with the Moderation module enabled and Discord Timeout Members permission. The required options are user and rule; details is optional. State the exact names of all three fields without asking for evidence or case contents in the ticket.",
    ),
    (
        "/note",
        "With the Moderation module enabled and Discord Timeout Members permission, use Vozen Helper /note with the required options user and content to add a note as a case for that member in this server. Keep user and content verbatim as option names. Do not ask them to post the note or any case details in the ticket.",
    ),
    (
        "/reason",
        "Use Vozen Helper /reason with the Moderation module and Discord Timeout Members permission to update the reason on an existing case in this server. Both options are required: case is the numeric case number shown in /cases and reason is the replacement text. Name both options literally and ask for no case contents.",
    ),
    (
        "/kick",
        "In Vozen Helper, /kick removes the member from this server. Select the member with required option user. The Discord form makes reason optional, and server policy can require it. The moderator and bot need Kick Members permission and must satisfy Discord role hierarchy. Explicitly say it removes the member from the server and keep user and reason as the exact option names.",
    ),
    (
        "/ban",
        "In Vozen Helper, /ban bans the selected member in the current server until it is lifted. Select required user and optionally enter reason, which server policy can require. The moderator and bot need Ban Members permission and must satisfy role hierarchy. Explicitly say the ban lasts until lifted and keep user and reason as the exact option names.",
    ),
    (
        "/timeout",
        "Use Vozen Helper /timeout with the required user option. The optional seconds option defaults to 600; the server applies 1 second to 28 days. The Discord form makes reason optional and server policy can require it. The moderator and bot need Timeout Members permission and must satisfy role hierarchy. Keep the literal option names user, seconds and reason.",
    ),
    (
        "/tempban",
        "Use Vozen Helper /tempban with required user and duration, for example 10m. The optional reason field can be required by server policy. The Helper schedules an unban for the end of the specified duration. The moderator and bot need Ban Members permission and must satisfy role hierarchy. Preserve the exact field names user, duration and reason.",
    ),
    (
        "/softban",
        "Explain the current public implementation of Vozen Helper /softban. It bans the required user and then attempts to unban them. It requests zero seconds of message deletion, so tell the user it does not clear message history. The moderator and bot need Ban Members and must satisfy role hierarchy. Name the required user and optional reason fields verbatim. Server policy can require reason.",
    ),
    (
        "/untimeout",
        "Use Vozen Helper /untimeout to remove an existing timeout in the current server. Select the member in the required option user. Both the moderator and the Helper need Timeout Members permission and must satisfy role hierarchy. Keep the option name user.",
    ),
    (
        "/unban",
        "Use Vozen Helper /unban in the server where the ban applies. Enter the banned user’s Discord ID in the required text option user_id. The moderator and bot need Ban Members permission. Tell them to put the ID in Discord only. Do not ask for a real ID in the ticket.",
    ),
    (
        "/purge",
        "Explain that Vozen Helper /purge immediately deletes recent messages in the current channel. It requires Manage Messages and the integer option count. The server moderation policy can impose a lower cap than 100 messages. Give the exact option name count, and explain the effect before suggesting a command. Do not ask for message contents.",
    ),
    ("/afk", "In Vozen Helper, use /afk with the optional reason option to set your away status in this server. Run /afk without options to clear it. This requires the Reminders feature. Use the exact option name reason and do not ask the user for their real reason."),
    (
        "/remind",
        "In Vozen Helper, fill the required time and text fields. For a delay use /remind time:10m text:Team meeting. For a clock time use 24-hour HH:MM, for example /remind time:09:30 text:Team meeting. This schedules the next occurrence in the server's fixed UTC offset. In the Helper dashboard, the field is labelled Reminder timezone. Fixed offsets stay the same across daylight saving changes. Helper posts in the channel where it was scheduled. Daily or weekly repetition and mentions depend on the server's Reminders settings. For a daily reminder, fill time and text and choose Daily in repeat. For a weekly reminder, choose Weekly. If recurring reminders are disabled, ask a server manager to check Reminders settings. Leave repeat empty for a one-off reminder. Preserve the exact command options, Reminder timezone and choice labels Daily and Weekly.",
    ),
    (
        "/tag",
        "Use /tag with the required name option to show one saved response in this server. Describe the option in words without angle brackets, or use the concrete example /tag name:rules only if a tag named rules exists. Names are case-insensitive. If the reply is Tag not found, check the exact saved spelling with /tags with no options. If the feature is disabled, ask a server administrator to enable Custom commands in the Helper dashboard. Keep the dashboard label Custom commands verbatim.",
    ),
    (
        "/tags",
        "Translate this entire answer, keeping /tags and Custom commands verbatim: /tags lists saved tags. There are no tags yet means this server has no saved tags. If it says the feature is disabled, ask a server administrator to enable Custom commands in that server's Vozen Helper dashboard, then retry /tags.",
    ),
    (
        "/birthday-set",
        "In the relevant server with the Vozen Helper Birthdays module enabled, run /birthday-set with both required integer options month (1 to 12) and day (a valid day for that month). February 29 is accepted. The command stores day and month for the caller in that server, without a year. State the exact option names. Tell the user to enter the date in Discord only, without asking them to post it in the ticket.",
    ),
    (
        "/birthday-remove",
        "Run Vozen Helper /birthday-remove without options in the server where you saved the birthday. The Birthdays module must be enabled. This removes your own saved day and month for that server. Do not ask for the date.",
    ),
    (
        "/tag-set",
        "The caller needs Manage Server and Custom commands must be enabled in the Helper dashboard. Use /tag-set with required name and content options to save a reusable response. Reusing an existing name replaces its content. Explicitly include both prerequisites, keeping Manage Server and Custom commands verbatim.",
    ),
    (
        "/tag-delete",
        "With Manage Server, use /tag-delete with the required name option to remove one saved response. Use /tags with no options to list the names first. Custom commands must be enabled in this server's Helper dashboard. Keep the dashboard label Custom commands verbatim.",
    ),
    (
        "/rank",
        "In Vozen Helper, use /rank without options to show your own XP, level and rank card, or use the optional user option to select a member. The reply is visible in the channel. If the command is disabled, a server administrator can enable Levels & XP in the Helper dashboard.",
    ),
    (
        "/leaderboard",
        "Use Vozen Helper /leaderboard without options to see this server's XP rankings. It excludes members who opted out. The reply can be public or private according to the server's settings. If disabled, ask a server administrator to enable Leaderboard in the Helper dashboard.",
    ),
    (
        "/leaderboard-privacy",
        "Explain both Vozen Helper choices and quote the two exact commands. Use /leaderboard-privacy opt_out:true to hide your XP from this server's leaderboard, or /leaderboard-privacy opt_out:false to show it again. This setting changes leaderboard visibility only; it does not erase XP or make /rank private.",
    ),
    (
        "/achievements",
        "Use Vozen Helper /achievements without options to see your own community achievements in a private Discord reply. Newly unlocked milestones can be announced separately in a Discord channel. If disabled, ask a server administrator to enable Achievements in the Helper dashboard.",
    ),
    (
        "/serverstats",
        "Use Vozen Helper /serverstats without options for the message total. In the Helper dashboard select Features > Stats channels > Configure, then Server statistics. If disabled, a server administrator can enable Stats channels. Reporting window (days) chooses how many recent saved daily snapshots to include, usually seven by default. Gaps can make those snapshots span more calendar days than the count shown by /serverstats. Show publicly controls who sees the summary. Keep command and dashboard labels verbatim.",
    ),
    (
        "/crypto",
        "In Vozen Helper, /crypto looks up prices without making trades. Say that it uses CoinGecko IDs in required coins and that currency is optional. Give exactly /crypto coins:bitcoin,ethereum currency:eur as an example. Include the dashboard label Crypto queries for the server manager if the command is disabled. Keep the label and example verbatim.",
    ),
    (
        "/gas",
        "In Vozen Helper, /gas reads a gas quote using the configured default network when you omit the optional network option. To select Base, use exactly /gas network:base. Available choices are Ethereum, Polygon, Arbitrum and Base. Include the dashboard label Gas tracker for the server manager if the command is disabled. Keep the label and example verbatim.",
    ),
    (
        "/search",
        "In Vozen Helper, /search requires provider and query. Choose a provider enabled by your server. Give exactly /search provider:wikipedia query:Lisbon as an example. Other listed providers are YouTube, Twitch, AniList and Bluesky. Include the dashboard label Search for the server manager if the feature is disabled. Keep the label and example verbatim.",
    ),
    (
        "/emojis",
        "Translate this entire answer, keeping /emojis and Emojis verbatim: /emojis lists the server's custom emojis. No custom emojis are configured in this server means there are no custom emojis. If it says the feature is disabled, ask a server administrator to enable Emojis in that server's Vozen Helper dashboard, then retry /emojis.",
    ),
    (
        "/invites",
        "Use Vozen Helper /invites without options to privately view usage of active invitations in this server. The member and bot need Manage Server. If disabled, have a server manager review Invite tracker in the Helper dashboard. Keep Manage Server and Invite tracker verbatim. Do not ask for invite links or codes.",
    ),
    (
        "/shop",
        "Use /shop to browse the server's community rewards and their credit prices. Opening the shop by itself does not buy anything. Access: Free.",
    ),
    (
        "/balance",
        "/balance: Show your community balance. Access: Free.",
    ),
    (
        "/daily",
        "Run Vozen Helper /daily without options to claim community credits in this server. State that the Economy feature must be enabled and sets the reward amount. The 24-hour cooldown starts at the last successful claim. Use /balance to check the total. Do not guess the amount.",
    ),
    (
        "/work",
        "Run Vozen Helper /work without options to claim community credits in this server. State that the Economy feature must be enabled and that its settings determine the reward and cooldown. This cooldown is separate from /daily. Use /balance to check the total and do not guess the amount or interval.",
    ),
    (
        "/economy-top",
        "Use Vozen Helper /economy-top without options to privately see up to 10 community credit balances ranked in this server. For your own balance use /balance. If disabled, a server manager can enable Economy in the Helper dashboard. Keep Economy verbatim.",
    ),
    (
        "/temp-channel",
        "In Vozen Helper, a member with Manage Channels uses /temp-channel without options to set up the Creator Channel when Temporary channels is enabled. Members only need to join the Creator Channel to create an individual temporary voice room, without running a command themselves. State who sets up the Creator Channel and who joins it.",
    ),
    (
        "/embed",
        "Use Vozen Helper /embed with Manage Messages when the Embeds module is enabled. Provide the required text options title and description; color and footer are optional. If explaining color, show the concrete hex value #336699. Submitting publishes the embed in the current channel. Preserve all four option names literally.",
    ),
    (
        "/starboard-set",
        "Use /starboard-set and select the destination in its required channel option. Keep the exact option name channel in every reply, even when translating. The Starboard module must be enabled and the caller needs Manage Server. Helper posts starred messages that meet this server's star threshold in that destination. The confirmation shows how many stars are required.",
    ),
    (
        "/suggest",
        "Use Vozen Helper /suggest with the required option text, from 3 to 1000 characters, when Suggestions is enabled. The bot posts to the configured suggestions channel or the current channel if none is set. A server may configure a required role or a cooldown. Name the required option exactly as `text` even in translations, and preserve the slash command name.",
    ),
    (
        "/suggestion",
        "Use Vozen Helper /suggestion with Manage Messages when Suggestions is enabled. The required id is the numeric suggestion number shown on its post, and status must be pending, approved, denied or considered. Name both required options and list all four accepted values verbatim.",
    ),
    (
        "/giveaway-start",
        "Use Vozen Helper /giveaway-start with Discord Manage Server permission and the Giveaways module enabled. State the permission and module separately. The required fields are prize (1 to 200 characters) and duration (1 minute to 7 days; 10m is an example). The optional fields are winners (1 to 20) and required_role; if omitted they use configured defaults. The command posts in the current channel. Preserve all four literal field names.",
    ),
    (
        "/gstart",
        "Explain that the short command /gstart is the older name for /giveaway-start. Write both command names literally in the answer, using inline code and keeping each slash attached to its name. It requires Manage Server and the Giveaways module, with required fields prize and duration (example 10m) and optional fields winners and required_role. Keep all field names unchanged.",
    ),
    (
        "/giveaway-end",
        "Use Vozen Helper /giveaway-end with Manage Server and the required integer option id. Use the local number shown on the giveaway post or in /giveaway-list. This closes that active giveaway early and announces the outcome in its original channel.",
    ),
    (
        "/gend",
        "The short command /gend has the same function as /giveaway-end. Write both command names literally in the answer, using inline code and keeping each slash attached to its name. It requires Manage Server and the required integer option id, using the local giveaway number from the post or /giveaway-list. It closes the active giveaway early.",
    ),
    (
        "/giveaway-list",
        "Use /giveaway-list without options to list active giveaways in this server when Giveaways is enabled. The list is read-only and shows each local ID and time remaining. /glist is its legacy alias. Access: Free.",
    ),
    (
        "/glist",
        "Say to run /glist without options to list the active giveaways in the current server. State that /glist is the older name for /giveaway-list and show both commands literally using inline code, without inserting spaces after the slash. The result lists the local ID and time remaining.",
    ),
    (
        "/greroll",
        "Use Vozen Helper /greroll with Manage Server and the required integer option id, the local giveaway number from its post. The giveaway must be ended and have at least one participant. It selects one of the existing participants and may select the same winner again. Keep the option name id.",
    ),
    (
        "/poll",
        "With Polls enabled in Vozen Helper, use /poll and fill the required question, option1 and option2 fields. For four answers, also fill option3 and option4. The optional option5 adds a fifth answer. The optional duration overrides the Polls module default, for example duration:1h. The optional Poll channel setting in the Helper dashboard sends polls to that channel; if left empty, the poll appears where /poll was used. Members vote with the buttons and can replace their vote by choosing another option while the poll is open. Helper shows totals when the poll ends.",
    ),
    (
        "/workflow-create",
        "The member needs the Discord Manage Server permission. Separately, the Workflows module must be enabled in the Helper dashboard; it is not a Discord permission. Use /workflow-create with required name and exactly one action: reply for text or emoji for one Unicode reaction. Use the optional contains field to limit matches to a specific phrase. Use /workflow-list to find the resulting ID and /workflow-dry-run to preview its response. Preserve the option names verbatim.",
    ),
    (
        "/workflow-list",
        "Use Vozen Helper /workflow-list without options to privately list up to 25 message automations with their IDs, trigger and enabled or disabled state. It only reads the list. If Helper reports that Workflows is disabled, ask a server manager to check Workflows in the Helper dashboard.",
    ),
    (
        "/workflow-dry-run",
        "Use /workflow-dry-run to preview an existing workflow without executing its action. Supply the workflow ID in the required id option and a sample message in the required message option. Use /workflow-list to find the workflow ID. Requires Manage Server and an enabled Workflows module in the Helper dashboard.",
    ),
    (
        "/workflow-toggle",
        "The member needs the Discord Manage Server permission. Separately, the Workflows module must be enabled in the Helper dashboard; it is not a Discord permission. Use /workflow-list to find the workflow ID. Run /workflow-toggle with the required id and enabled options. Use enabled:false to pause the rule immediately while keeping its configuration, or enabled:true to resume it. Keep id, enabled:false and enabled:true verbatim.",
    ),
    (
        "/workflow-delete",
        "The member needs the Discord Manage Server permission. Separately, the Workflows module must be enabled in the Helper dashboard; it is not a Discord permission. Confirm the rule in /workflow-list and use /workflow-delete with the required id option to remove that rule. If the person wants only to pause it, use /workflow-toggle with id and enabled:false. Do not claim that a rule was removed. Keep all command and option names verbatim.",
    ),
    (
        "/ticket-panel",
        "Run Vozen Helper /ticket-panel without options to post a new panel with an Open ticket button. It uses the panel channel selected in the Helper dashboard, or the current channel if none is configured. The command requires the Discord Manage Channels permission and the Tickets module enabled. Keep /ticket-panel and Open ticket verbatim.",
    ),
    (
        "/ticket-config",
        "Use Vozen Helper /ticket-config with only the optional settings you mean to change: staff_role for the staff role, transcript_channel for the transcript destination, and sla_minutes for a reminder between 5 and 1440 minutes. The command requires the Discord Manage Channels permission and the Tickets module enabled. Keep all three option names verbatim. Do not ask for transcript contents.",
    ),
    (
        "/ticket-update",
        "Use Vozen Helper /ticket-update in the ticket channel with at least one option: priority, category or note. The category option changes the internal ticket label; moving the channel to a Discord category is a separate action. To mark a ticket urgent use exactly /ticket-update priority:urgent. The command requires the Discord Manage Channels permission and the Tickets module enabled. The note is internal. Keep the three option names verbatim and do not ask for actual notes.",
    ),
    (
        "/ticket-rate",
        "Only the member who opened a closed Vozen Helper ticket can run /ticket-rate in that ticket channel. The required score is an integer from 1 to 5. Give the exact example /ticket-rate score:5 and state that the Tickets module must be enabled.",
    ),
    (
        "/rolepanel",
        "First state explicitly that both the staff member and Helper need the Discord Manage Roles (MANAGE_ROLES) permission. Enable Role panels in the Vozen Helper dashboard. Use the standalone /rolepanel command. Describe its fields only in prose: required title and role1; role2 through role5 are optional. Do not write a colon-based command template, angle brackets, placeholders or invented title/role values. A saved Panel channel is the destination. With no Panel channel configured, Helper uses the current channel. The Discord role hierarchy applies to both. Integration-managed roles, including bot roles, cannot be offered. Use a regular role below Helper's highest role that the staff member can manage. Keep the command, option names and the Panel channel label verbatim.",
    ),
    (
        "/slowmode",
        "In the channel to configure, use Vozen Helper /slowmode with the required integer seconds option, from 0 to 21600. Give both exact examples: /slowmode seconds:10 sets a ten-second delay and /slowmode seconds:0 turns it off. The caller needs Manage Channels and the Helper Moderation module must be enabled.",
    ),
    (
        "/userinfo",
        "Run /userinfo and select the Discord account in the required user option. To check your own account creation date, select yourself. The command shows basic user information, including the account creation date. Do not ask for account data.",
    ),
    (
        "/quarantine",
        "With the Moderation module enabled, use /quarantine with the required user and optional reason. Always say it saves the member's original roles and attempts to remove them. The moderator needs Moderate Members and Manage Roles, and Helper needs Manage Roles and sufficient role hierarchy. Always include the exact Discord field names user and reason in the reply, even when translating. Label user as required and reason as optional.",
    ),
    (
        "/unquarantine",
        "With Moderation enabled, use /unquarantine. Explicitly say it restores the member's saved roles. Always include the literal field name user and say it is required, even when translating. The moderator needs Moderate Members and Manage Roles; Helper needs Manage Roles and sufficient role hierarchy. If any roles cannot be restored, their pending state remains saved for a retry.",
    ),
    (
        "/join-gate",
        "The member needs Discord Manage Roles permission, and the Join Gate module must be enabled in the Helper dashboard. Use /join-gate with the required Boolean enabled and the optional role and min_age_days options. The role option is the quarantine role used before verification; set the separate Role for verified members in Join protection, Actions. In Portuguese those labels are Cargo de quarentena, Cargo para membros verificados, Proteção de entrada and Ações. Do not tell the user to use the same role in both fields. min_age_days sets the chosen minimum account age in days, an integer from 0 to 365, and defaults to 0 when omitted. Helper flags accounts younger than that chosen minimum. Any configured roles must be manageable. Keep enabled, role and min_age_days verbatim. In Portuguese, use cargos for Discord roles.",
    ),
    (
        "/verify-panel",
        "Use /verify-panel in the channel where the panel should appear. Explicitly say the command takes no options. Requires Manage Server, Join Gate enabled and a verified-member role configured in the Join Gate dashboard which Helper can assign. The panel posts a Verify button. A role for unverified new members is separate from the verified-member role.",
    ),
    (
        "/lockdown",
        "With Moderation enabled, /lockdown applies server-wide messaging restrictions to the default everyone role in text and announcement channels and saves their previous overwrites. The moderator needs Manage Channels. Helper needs Manage Roles (Manage Permissions) in the affected channels to edit their overwrites. Always write the role name everyone as plain text without an at sign. reason is optional. Give /unlock without options as the counterpart for restoring those saved overwrites. State the server-wide scope.",
    ),
    (
        "/unlock",
        "With Moderation enabled, /unlock takes no options and reverses a Helper lockdown by restoring the saved permission overrides for the default everyone role in text and announcement channels. The moderator needs Manage Channels. Helper needs Manage Roles (Manage Permissions) in the affected channels to restore the overwrites. Always write the role name everyone as plain text without an at sign. It uses that saved state; individual manually changed channel permissions are a separate issue.",
    ),
    (
        "/anti-raid",
        "Set up Anti-raid in the Helper dashboard first. A moderator with Manage Server can then use /anti-raid, including to re-enable an existing configuration with enabled:true. enabled is a required Boolean. Optional joins and window_seconds set the join threshold and time window. Optional incident_minutes sets the containment duration from 1 to 120 minutes. Give /anti-raid enabled:true incident_minutes:15 as an example. Omitted options keep their existing values. Keep slash option names exact.",
    ),
    (
        "/security-mode",
        "The member needs Discord Manage Server permission. Separately, enable the Helper dashboard module named Audit and permissions. Use /security-mode shadow:true for logging and alerts for anti-raid and anti-nuke without automatic containment. The required option is shadow. Turning shadow off allows configured responses to apply limited containment. Keep the exact slash example and option name.",
    ),
    (
        "/anti-nuke",
        "The member needs Discord Manage Server permission. Separately, enable the Helper dashboard module named Audit and permissions. Use /anti-nuke to configure Helper's response to destructive Discord audit-log events. Name the required Boolean enabled and optional actions and window_seconds. Keep the exact option names. In shadow mode the guard records and alerts without automatic containment. Do not invent another slash option.",
    ),
    (
        "/event-create",
        "To create an external Discord scheduled event with Vozen Helper, enable Events and use /event-create with the required options name, start and location. The caller and bot need Discord's Create Events permission. For example, start:30m means 30 minutes from now, and the optional end:1h means one hour after the start. Full timestamps with a time zone also work. If end is omitted, the server's default event duration applies. The optional capacity sets the Helper registration limit from 1 to 100000.",
    ),
    (
        "/event-list",
        "Run Vozen Helper /event-list without options to see scheduled events in the current server. Copy the full numeric ID shown after # to use as event_id in commands such as /event-register or /event-attendees.",
    ),
    (
        "/event-edit",
        "With Events enabled and Manage Events, use /event-list to find the full numeric ID, then /event-edit with the required event_id. Set at least one of name, start, end, location or description; location is for external events only. An already completed or cancelled event cannot be edited. If the event is not found, check the current server and /event-list. Keep event_id and the field names verbatim.",
    ),
    (
        "/event-register",
        "Vozen Helper /event-register registers you for a scheduled event in this server. Paste the full Discord event ID into the required event_id option. If the event is full, you join the waitlist. When someone with a confirmed place removes their registration, the next person on the waitlist gets the place.",
    ),
    (
        "/event-unregister",
        "Use Vozen Helper /event-unregister with the required event_id option and the full numeric Discord event ID without #. Explain that it removes only your own Helper registration, leaving the event in place. If a confirmed place opens, the next person on the waitlist can be promoted.",
    ),
    (
        "/event-checkin",
        "Use Vozen Helper /event-list to find the full Discord event ID, then paste it into the required event_id option of /event-checkin in the same server. You need a confirmed /event-register place. A waitlisted member must first get a confirmed place. Keep event_id and the command names verbatim. Do not ask them to send their ID to the assistant.",
    ),
    (
        "/event-attendees",
        "With Discord's Create Events permission, use Vozen Helper /event-attendees and paste the full Discord event ID into the required event_id option. This lists registrations for that scheduled event in the current server and marks checked-in records separately from the other registrations. It shows up to 25 entries without pagination and does not display a separate waitlist label. Keep the option name event_id as written.",
    ),
    (
        "/event-cancel",
        "With Events enabled and Manage Events, use /event-list to find the event in this server and /event-cancel with the required event_id. Give the exact option name event_id and say it takes the full numeric ID without #. The command removes the selected Discord scheduled event, so use it only when removal is intended.",
    ),
];

pub(super) const MUSIC: &[(&str, &str)] = &[
    (
        "/play",
        "Join a voice channel and use /play to start a Vozen Music station. The station option is optional. Music needs View Channel, Connect and Speak in that voice channel. The public Vozen plan comparison lists curated stations under Free and My Station under server Premium. Do not claim the user's plan was checked.",
    ),
    (
        "/station",
        "To switch stations during playback, join the voice channel where Vozen Music is playing. Run /station and select a station in the required station option. The public Vozen plan comparison lists curated stations under Free, station-change benefits under Plus and Premium, and My Station under server Premium. Do not claim a specific limit or a verified entitlement.",
    ),
    (
        "/nowplaying",
        "Join the same voice channel as Vozen Music and use /nowplaying to see the current track, artist, license and source. Access: Free.",
    ),
    ("/pause", "Join the same voice channel as Vozen Music and use /pause to pause the station. Access: Free."),
    ("/resume", "Join the same voice channel as Vozen Music and use /resume to resume the station after pausing. Access: Free."),
    (
        "/skip",
        "The public Vozen plan comparison lists Music track skipping under personal Plus and server Premium. Start a station with /play if needed and join the same voice channel as Vozen Music. Run /skip without options. The server's skip settings determine who can skip and whether it skips immediately or records a vote. When plan checks are configured, personal Vozen Plus or active server Vozen Premium lets an eligible listener start a vote or skip immediately. In Majority vote, an eligible Free listener can join an already started vote without opening one. A successful skip does not establish a subscription. Do not claim to know the user's plan or server settings, or treat a command response as proof of an active plan.",
    ),
    (
        "/stop",
        "/stop: Stop the station and leave the voice channel. Access: Free.",
    ),
    (
        "/volume",
        "With a station active, join the same voice channel as Vozen Music and run /volume without options to check the current level for free. If DJ-only controls or Lock the player is enabled, /volume still requires a configured DJ role or server management permission (Manage Server, Administrator or server ownership). The level option accepts 0 to 100. The example /volume level:40 changes shared playback for the whole call and saves the level for future sessions that use shared controls. Attribute the plan information to the public plan comparison, which lists shared call volume under server Premium. That requirement applies when plan checks are configured; same-call and server control permissions still apply. Do not infer the current server's plan.",
    ),
    (
        "/sleep",
        "Use /sleep while a station is active and you are in the same voice channel as Vozen Music. The minutes option accepts 1 to 720. Use exactly /sleep minutes:30 to stop shared playback after 30 minutes. Run /sleep without options to check the timer or /sleep cancel:true to cancel it without stopping playback. Give both examples and explain that minutes and cancel:true cannot be used together.",
    ),
    ("/panel", "Join the same voice channel as Vozen Music and use /panel. The bot posts a fresh player panel in that voice channel's chat. Access: Free."),
    (
        "/like",
        "For Vozen Music, join the same voice channel as the bot while a station is playing and run /like without options. It sets the current recording to Liked for you in this server and confirms privately. To toggle a like, press the heart in the player, or use /library to remove a rating by its recording ID.",
    ),
    (
        "/dislike",
        "For Vozen Music, join the same voice channel as the bot while a station is playing and run /dislike without options. It sets the current recording to Disliked for you in this server, replacing your previous rating for that recording. The confirmation is private. Use /library to review your ratings.",
    ),
    (
        "/library",
        "Run Vozen Music /library without options to see your ratings in the current server. Use the page option to see more results. The remove and clear options manage existing ratings; leave them out when viewing. The command is free.",
    ),
    (
        "/profile",
        "Run Vozen Music /profile without options for your private time-in-call profile in this server. This is free. The time shown is for calls while Music was playing and the member was not deafened. Collection and leaderboard visibility are separate fields. Use /privacy to review those preferences. This time cannot serve as proof that the listener heard the audio. Do not guess the user's totals, preferences or account state. Do not describe undocumented tracking rules.",
    ),
    (
        "/leaderboard",
        "Run Vozen Music /leaderboard without options to see this server's opted-in leaderboard. This is free. Do not infer who appears on it or whether a specific member listened.",
    ),
    (
        "/privacy",
        "In Vozen Music, /privacy without options privately shows your listening statistics settings for the current server: time-in-call tracking and leaderboard visibility. Use /privacy visible:false to hide your leaderboard entry while keeping your stats. Use /privacy enabled:false to stop collecting more listening time while keeping the time already recorded. Explain those differences without recommending deletion unless requested.",
    ),
    (
        "/radio-mode",
        "With Manage Server, use /radio-mode mode:always to keep an active Vozen Music station running when the call empties. To check the current mode, use /radio-mode without options. The public plan comparison lists a fixed voice channel under server Premium. Do not infer the server's plan or whether a vote is needed for this account.",
    ),
    (
        "/skip-settings",
        "Vozen Music /skip-settings requires Manage Server. With no options it reads the current policy. The access setting offers Everyone in the call or Moderators only. For moderator access, choose Moderators only in access and use add-role to add an existing role or remove-role to remove it. When Moderator roles is empty, people with Discord moderation permissions are eligible. Server managers remain eligible with or without listed roles. The mode and majority-scope settings govern voting, and saving settings clears current votes. Keep the exact option names and Discord choices.",
    ),
    (
        "/settings",
        "Run Vozen Music /settings without options to get a private link to the current server's Music dashboard. This opens settings and does not apply any changes. If it takes you to Your account on Vozen.org, open Manage Vozen Music when signed in, or use Log in with Discord if prompted. Select the intended server if the picker appears. The dashboard includes skip rules, voting and moderator roles.",
    ),
    ("/help", "Run Vozen Music /help to see the command groups in Discord, or open Commands on Vozen.org and select Vozen Music. The curated stations are available for free. Some features depend on the plan; use the public Premium comparison to check them."),
    ("/support", "Run Vozen Music /support to get the invite to the Vozen Support Discord. The command only points to the support server. To get help, open the server and start a support ticket."),
    (
        "/invite",
        "Run Vozen Music /invite to get the Discord authorization link. Open it, pick the intended server and review Discord's authorization prompt. If Music is not already available where you are, open the Vozen Music page on Vozen.org and choose Add to Discord. Do not claim the installation has happened.",
    ),
    (
        "/feedback",
        "Translate this whole answer, keeping /feedback verbatim: /feedback gives you the link to the Vozen Support Discord. Running the command does not send feedback. Open the support server to share your feedback yourself.",
    ),
];

pub(super) const TTS: &[(&str, &str)] = &[
    (
        "/invite",
        "Give two short sentences about Vozen TTS. First, /invite without options gives the Discord authorization link to add the bot to another server. Second, if the bot is not available, use Add to Discord on the Vozen TTS product page. Include both methods and keep Add to Discord verbatim. Do not claim installation has happened.",
    ),
    (
        "/vote",
        "Explain Vozen TTS /vote without options: it displays the top.gg link and the user casts the vote on top.gg. An eligible vote gives 24 hours of Plus, up to 4 rewards in a rolling 30-day period and at most 48 hours banked. Users can still vote to support Vozen after reaching the reward limit. Do not claim to know the user's eligibility.",
    ),
    (
        "/help",
        "Use Vozen TTS /help without options to open its command guide in Discord. The public alternative is Commands on Vozen.org with Vozen TTS selected. Give both ways and keep the labels /help and Commands verbatim.",
    ),
    (
        "/join",
        "Join the intended Discord voice channel yourself and run Vozen TTS /join without options. If Discord says the application did not respond, first check the voice channel member list. If Vozen TTS appears in the same channel, no need to repeat /join. Do not assume audio is playing. If it is absent, ask a server moderator to check View Channel, Connect and Speak for Vozen TTS, including channel and category overrides, and try a channel the bot can access. Do not claim to have inspected the channel or changed permissions.",
    ),
    (
        "/leave",
        "Use Vozen TTS /leave without options to disconnect the bot from the server's voice call. Use /skip for just the current audio or /shut-up to stop playback and clear the queue without disconnecting.",
    ),
    (
        "/tts",
        "Give two short sentences about Vozen TTS. First, explain that for live playback the user and bot need to be in the same Discord voice channel, using /join if needed, then use /tts with the required text option. Second, give /tts-file with text as the private audio file option without a call.",
    ),
    (
        "/tts-file",
        "Translate this entire answer into the requested language, keeping /tts-file and text verbatim: Use /tts-file with the required text option (up to 500 characters) to create a private audio file. You do not need to join a voice call.",
    ),
    (
        "/skip",
        "Give two short sentences. First, explain that Vozen TTS /skip without options skips only the current audio, keeps the rest of the queue, and needs an active voice session. Second, say to use /shut-up to stop playback and clear the whole queue.",
    ),
    (
        "/queue",
        "Explain the complete Vozen TTS /queue group. Start with /queue show without options to see pending items. In the same reply, list the other five exact commands: /queue remove, /queue clear, /queue skip, /queue pause and /queue resume. Give names only for those five; do not tell the member to run a destructive action.",
    ),
    (
        "/queue show",
        "Use Vozen TTS /queue show without any options. The private response shows pending item IDs, the source, priority lane and time waiting. It does not show the text being read.",
    ),
    (
        "/queue remove",
        "Use /queue show to copy the pending item's ID, then /queue remove with the required id option. Members can remove their own pending items, including from outside voice. Manage Server permits removing any pending item. If the item already played or was removed, it may be unavailable.",
    ),
    (
        "/queue clear",
        "Give both cases in two short sentences. First, /queue clear without options stops current playback and clears the server's playback queue and needs Manage Server and the same voice channel as Vozen TTS. Second, to remove only one pending item, use /queue remove with the id from /queue show.",
    ),
    (
        "/queue skip",
        "Use Vozen TTS /queue skip without options to skip the current audio in the queue. It requires Manage Server and being in the same voice channel as Vozen TTS. It leaves the pending queue intact.",
    ),
    (
        "/queue pause",
        "Use Vozen TTS /queue pause without other options while audio is playing. It requires Manage Server and being in the same voice channel as Vozen TTS. Pending items remain in the queue.",
    ),
    (
        "/queue resume",
        "Use Vozen TTS /queue resume without other options to continue paused audio. It requires Manage Server and being in the same voice channel as Vozen TTS.",
    ),
    (
        "/shut-up",
        TTS_STOP_PLAYBACK,
    ),
    (
        "/laugh",
        "Join a voice channel and use /join to bring Vozen TTS into the same call. Then run /laugh without options to hear it laugh in your current voice.",
    ),
    (
        "/joke",
        "Join a voice channel and use /join to bring Vozen TTS into the same call. For /joke, select the desired language in the required language field, such as English. Set the required laughter field to false for a joke without laughter or true to add laughter. The engine option is optional. Keep the Discord field names verbatim.",
    ),
    (
        "/rizz",
        "Use Vozen TTS /rizz for a pickup line. It is available with personal Vozen Plus or Vozen Premium for the server. Use the exact plan names Vozen Plus and Vozen Premium. Join the same Discord voice channel as Vozen TTS, using /join if needed. State that language and engine are required and sound is optional for the ending effect. Keep language, engine and sound verbatim in every reply language. Do not claim to know the user's subscription.",
    ),
    (
        "/sound",
        TTS_SOUNDBOARD,
    ),
    (
        "/8-ball",
        "For /8-ball, enter a yes-or-no question in question, choose English in language and Piper in engine. All three options are required. Example question: Will it rain tomorrow? The command can reply in text without joining a voice channel. Use the concrete example and keep the Discord option names and choices as written.",
    ),
    (
        "/fortune",
        "Use /fortune to get a fortune. For spoken playback, join a voice channel and run /join to bring Vozen TTS into the same channel before using /fortune. Choose Portuguese in language and Piper in engine as the example. Both options are required. The command can reply in text without a voice channel. Keep the option names and choices as written.",
    ),
    (
        "/cast",
        "Use Vozen TTS /cast without options to open the character assignment panel. Start the reply with the exact /cast command and say it takes no options. The panel assigns fictional characters to people in your Discord voice call. Join the same voice channel as Vozen TTS, using /join if needed. In the private panel, choose a theme, language and voice engine, then click Reveal cast. Keep Reveal cast verbatim.",
    ),
    (
        "/fact",
        "Use /fact to get a random fact. Choose English in language and Piper in engine as the example. Both options are required. The command can reply in text without a voice channel. Keep the option names and choices as written.",
    ),
    (
        "/wyr",
        "Use /wyr for a would-you-rather question. For spoken playback, join a voice channel and run /join to bring Vozen TTS into the same channel before using /wyr. Choose Portuguese in language and Piper in engine as the example. Both options are required. The command can reply in text without a voice channel. Keep the option names and choices as written.",
    ),
    (
        "/birthday",
        "Explain the Vozen TTS birthday greeting in the current server. Use /birthday set to save the day and month, /birthday show to check them privately, or /birthday clear to remove the saved date. Name all three full commands. The voice greeting uses the matching calendar day in UTC when you join the voice channel where TTS is connected and TTS is enabled. Do not ask for the date.",
    ),
    (
        "/birthday set",
        "Use Vozen TTS /birthday set in the relevant server. Both integer options day (a valid day for that month) and month (1 to 12) are required, with no year. February 29 is accepted; February 30 is invalid. Keep the exact option names day and month. Tell the user to enter the date in Discord only, without asking them to post it in the ticket.",
    ),
    (
        "/birthday clear",
        "Use Vozen TTS /birthday clear without options in the server where you saved the birthday. It removes only your own day and month in that server. Use /birthday show without options to check the result privately. Do not ask for the date.",
    ),
    (
        "/birthday show",
        "Use Vozen TTS /birthday show without options in the relevant server to privately view your saved day and month, or see that no birthday is set. It is read-only. Do not ask for their date of birth.",
    ),
    (
        "/privacy",
        "In Vozen TTS, /privacy erase opens a private confirmation for deleting eligible personal data and includes a Cancel option. If the goal is just to stop having messages read aloud, use /voice opt-out for that instead. The two actions have different effects. Preserve both command names and do not recommend confirming deletion without an explicit request.",
    ),
    (
        "/privacy erase",
        "In Vozen TTS, /privacy erase first opens a private confirmation with a Cancel option. Confirming deletes eligible personal settings, preferences, consent, stats and active free vote rewards. Paid rights and required financial records can remain, as can time-limited pseudonymous vote and current-month quota counters. Do not claim all records are erased.",
    ),
    (
        "/translate",
        TTS_TRANSLATION_GUIDANCE,
    ),
    (
        "/translate text",
        "/translate text translates one text privately with a configured provider, even if automatic translation is off. Explicitly say no voice call is needed. Use the required text option (up to 1000 characters). The optional locale selects a target language such as en or pt. Do not claim to know whether the provider is configured.",
    ),
    (
        "/translate language",
        "Use /translate language with the required locale option to choose your default target for written translation. For Portuguese use exactly /translate language locale:pt. This does not change the language of spoken playback. Keep the exact command and parameter names.",
    ),
    (
        "/translate speak-language",
        "Explain that /translate speak-language saves a personal preference, but the current Vozen TTS playback does not use it. The bot will not translate its speech through this setting. To save English, use exactly /translate speak-language locale:en. To clear the preference, use exactly /translate speak-language locale:off. Keep both exact examples. If a translation provider is configured, /translate text can translate text privately as a written alternative.",
    ),
    (
        "/translate status",
        TTS_TRANSLATION_STATUS,
    ),
    (
        "/translate enable",
        "With Manage Server, use /translate enable without options to turn on automatic written translations between channels. It requires a configured provider and at least one valid channel mapping. Use /translate status to check the provider and /translate map-list to see saved mappings. Do not claim enabling translation configures the provider or makes the bot speak translated messages.",
    ),
    (
        "/translate disable",
        "With Manage Server, use /translate disable without options to pause automatic written translation. The existing channel mappings stay saved. Use /translate status to confirm the state.",
    ),
    (
        "/translate clear",
        "With Manage Server, /translate clear disables automatic translation and deletes all server translation mappings and member translation preferences for that server, including personal opt-outs and target-language choices. Explain the scope before recommending it. If the goal is only to pause automatic translation and keep the settings, use /translate disable.",
    ),
    (
        "/translate map-add",
        "With Manage Server, use /translate map-add with the three required options source, destination and locale. Choose two distinct text channels in the same server and a target locale such as pt. Vozen must be able to view the source and view and send messages in the destination. Saving a mapping does not turn automatic translation on. Keep all three option names verbatim.",
    ),
    (
        "/translate map-remove",
        "With Manage Server, run /translate map-remove. Its required Discord option is named source in every language, including Portuguese. Explicitly include the literal option name source in the reply and tell the user to select the original text channel there. This removes only the selected mapping. Use /translate map-list to review saved mappings.",
    ),
    (
        "/translate map-list",
        "With Manage Server, run /translate map-list without options to view the server's current channel translation mappings.",
    ),
    (
        "/translate preview",
        TTS_TRANSLATION_PREVIEW,
    ),
    (
        "/translate opt-out",
        "Use /translate opt-out active:true to exclude your own messages from Vozen TTS automatic translation in this server. Use /translate opt-out active:false to allow your messages to be eligible again under the server settings. This is a personal preference. Give both exact boolean examples.",
    ),
    (
        "/top-speakers",
        "/top-speakers: See who Vozen has read the most — and daily streaks.",
    ),
    (
        "/server-stats",
        "Use Vozen TTS /server-stats without options in the relevant Discord server for totals of messages read and speakers. The free preview includes up to 3 top speakers. Personal Vozen Plus or server Vozen Premium includes up to 5 top speakers and adds streak and game statistics. The result is posted in the channel. Do not guess the user's plan or their statistics.",
    ),
    (
        "/premium",
        "Give two short sentences explaining the /premium command group. First, /premium info without options privately checks status and is read-only. Second, /premium activate lets the user confirm assigning an available server licence and /premium deactivate releases their activation in the current server, both with Manage Server. Include all three command names. For a status check direct the user to info and do not claim to know their plan.",
    ),
    (
        "/premium info",
        "In Vozen TTS, run /premium info without options in the relevant server for a read-only check in a private Discord response. It distinguishes personal Plus from Premium for the current server. If you have a server pass, it shows the used and total server seats. Keep the reply focused on this read-only command and ask for no account details.",
    ),
    (
        "/premium activate",
        "For Vozen TTS, run /premium activate without options in the target server with Discord Manage Server permission. An active Premium pass with an available, unassigned server seat is required. Confirm in the private Discord prompt to assign that seat to the current server. Include the permission, prerequisite and confirmation step. Describe availability, without implying that a seat is free of charge.",
    ),
    (
        "/premium deactivate",
        "For Vozen TTS, run /premium deactivate without options in the current server with Discord Manage Server permission. It releases only the licence seat you personally activated on that server, so you can use it elsewhere. It does not cancel your subscription. Include the ownership, permission and subscription distinction.",
    ),
    (
        "/transcribe",
        "Vozen TTS live transcription posts text from consenting speakers in the Discord text channel used to start the session. Include the exact commands /transcribe start for an eligible manager to start, /transcribe stop for a manager to stop the whole session, and /transcribe revoke for a participant to withdraw only their own consent. Starting requires Manage Server or Administrator and personal Vozen Plus or active server Premium. Each consenting speaker also needs their own eligible access.",
    ),
    (
        "/transcribe start",
        "For Vozen TTS /transcribe start, the user needs Manage Server or Administrator and either personal Vozen Plus or active server Premium, and Vozen must already be connected to the intended voice channel. Run it in the Discord text channel where transcripts should appear. Vozen has to post the consent announcement there. If it reports failed to post the announcement, check Vozen can view and send messages in that text channel or retry in a permitted one; the failed start rolls back. The optional language selects the spoken language. Each speaker must consent through the announcement button, labeled Consent to be transcribed in English, unless they already gave consent in that server. Each speaker needs personal Vozen Plus or server Premium. Keep /transcribe start, language and the English button label verbatim.",
    ),
    (
        "/transcribe stop",
        "With Manage Server, run Vozen TTS /transcribe stop without options to end the live transcription session for everyone in that server. If the participant only wants to stop their own transcription, use /transcribe revoke. Text already posted remains in Discord. Preserve both exact commands.",
    ),
    (
        "/transcribe revoke",
        "Use Vozen TTS /transcribe revoke without options to withdraw your own consent for future live transcription in this server. The command is personal and needs no Manage Server permission. Messages already posted remain in Discord. The server-wide stop command is separate; do not imply this command ends the whole session for other members.",
    ),
    (
        "/voice",
        "Keep the product name Vozen TTS verbatim. /voice config opens the personal setup panel for language, engine, voice and speed. /voice browse lists voices without changing the selection. /voice reset clears the personal model, speed and engine in this server so future speech follows the applicable defaults. The server default and spoken nickname stay set. Include all three controls and their purposes.",
    ),
    (
        "/voice set",
        "In Vozen TTS, use /voice set and choose a voice in the required model option to save your personal voice in this server. The optional speed accepts 0.5 to 2.0, and the optional engine autocomplete offers the compatible engines after model is selected. Kokoro requires model compatibility and personal Vozen Plus or server Premium. Keep model, speed and engine verbatim. Use /voice config instead if the user wants to choose the voice in a panel.",
    ),
    (
        "/voice config",
        "Translate this entire answer, keeping /voice config verbatim: Open /voice config to choose your language, engine, voice and speed. Save applies your selections. Choose Cancel to close the panel without saving changes.",
    ),
    (
        "/voice list",
        "Use Vozen TTS /voice list without options to see available voice models in a private Discord response. Use /voice browse if you want to filter the catalog by language. Neither changes the active voice.",
    ),
    (
        "/voice favorite",
        "Use /voice favorite with the required model option and select the voice to save in your personal favorites. This does not change your active voice. Use /voice favorites without options to check the list. Keep the Discord option name model verbatim in every language. Do not use placeholders.",
    ),
    (
        "/voice unfavorite",
        "Use /voice unfavorite with the required model option to remove that voice from your personal favorites. Use /voice favorites without options to find or check the saved models. Keep the Discord option name model verbatim in every language. Do not use placeholders.",
    ),
    (
        "/voice favorites",
        "Run /voice favorites without options to view the voices you saved to your own favorites.",
    ),
    (
        "/voice recent",
        "Run /voice recent without options to view up to ten voices you used recently.",
    ),
    (
        "/voice browse",
        "Use Vozen TTS /voice browse to open the private paginated voice catalog. Its optional filters are query (at most 50 characters), locale (two letters) and engine (all, local or google). Give exactly the example /voice browse locale:en engine:local. Keep the option names and example verbatim. Browsing does not change the active voice.",
    ),
    (
        "/voice reset",
        "In Vozen TTS, /voice reset takes no options and clears your saved personal voice (model, speed and engine) in this server. Future speech follows the applicable defaults. The user's spoken nickname and the server default stay set. To clear only the spoken nickname, use /voice nickname without options. Keep /voice reset and /voice nickname verbatim.",
    ),
    (
        "/voice detection",
        TTS_VOICE_DETECTION,
    ),
    (
        "/voice opt-out",
        "To stop Vozen TTS automatically reading your messages in this server, run exactly /voice opt-out. This subcommand takes no options. It changes your personal automatic reading preference. You can still explicitly request speech with /tts.",
    ),
    (
        "/voice opt-in",
        "Run /voice opt-in without options. Explicitly say this clears only your personal opt-out in this server. The server still needs automatic reading configured, and the normal channel and voice requirements still apply.",
    ),
    (
        "/voice preview",
        "In Vozen TTS, join a Discord voice channel and use /join so the bot is in the same call. Run /voice preview to play a short sample in that call. The model and engine options are optional and do not change your saved voice. If the user needs a private audio file outside a call, use /tts-file with its required text option.",
    ),
    (
        "/voice nickname",
        "Explain in two sentences. First, /voice nickname with the optional name option (up to 40 characters) sets what the bot calls the member when speaker announcements are enabled. Second, /voice nickname without options restores the member's Discord display name in that server and keeps their selected TTS voice, speed and engine. Keep name verbatim.",
    ),
    (
        "/voice effect",
        TTS_VOICE_EFFECT,
    ),
    (
        "/config",
        "Explain that Vozen TTS /config groups the current server settings and takes a subcommand. A member with Manage Server can run /config show without options for a private read-only view. Settings include the reading channel, automatic reading, character limit, and server default voice. If the question is broad, ask which setting they want to change and give no mutating command or reset.",
    ),
    (
        "/config tts-channel",
        "With Manage Server, use Vozen TTS /config tts-channel and select a text channel in the required channel option. Name that option exactly channel, even in Portuguese. Then use /config show to check the saved TTS channel and Auto-read. Selecting a channel does not turn on Auto-read if it is off.",
    ),
    (
        "/config auto-read",
        TTS_AUTO_READ,
    ),
    (
        "/config max-chars",
        "Explain that Vozen TTS sets the maximum characters per message with /config max-chars. Cover all three limits: the server default before configuration is 300 characters; /config max-chars accepts the required integer option value from 1 to 2000 and requires Manage Server, for example /config max-chars value:500; /tts-file uses an independent limit of 500 characters in its required text option and does not require joining a voice call. A configured server may differ from the default: /config show with Manage Server reads its current value. State all three limits even when the question mentions the command.",
    ),
    (
        "/config rate-limit",
        "With Manage Server, run /config rate-limit value:8 as an example. The required value is a whole number from 1 to 120 and sets the maximum messages read per minute for each user. Preserve the example as written.",
    ),
    (
        "/config role",
        "With Manage Server, use Vozen TTS /config role and pick the allowed role in the optional role option. This restricts message-based reading to members with that role. Run /config role with no option to remove the restriction. This does not delete the Discord role or change any member's Discord roles. Keep the option name role verbatim. /config show displays the current setting.",
    ),
    (
        "/config priority-role",
        "With Manage Server, use /config priority-role and select the accessibility role in the optional role option. It gives those members queue priority while keeping their usual voice. The same role cannot be both priority and blocked. Run /config priority-role with no option to remove it. Keep the option name role verbatim. /config show displays the current setting.",
    ),
    (
        "/config blocked-role",
        "With Manage Server, use Vozen TTS /config blocked-role and choose the blocked role in the optional role option. This prevents those members from adding audio to the queue, including through /tts. The same role cannot be both blocked and priority. Run /config blocked-role with no option to clear it. Keep the option name role verbatim.",
    ),
    (
        "/config enabled",
        "With Manage Server, use Vozen TTS /config enabled active:false to pause message-based speech (including auto-read and the voice channel chat), message-triggered auto-join, automatic translation and join greetings. Use /config enabled active:true to resume those features according to their own settings. Check Enabled in /config show. The manual /tts command remains available subject to its usual requirements. Keep both exact boolean examples and distinguish message-based speech from manual /tts.",
    ),
    (
        "/config x-said",
        "Use /config x-said active:true to announce the speaker before each message. To disable it use /config x-said active:false. Both require Manage Server.",
    ),
    (
        "/config auto-join",
        TTS_AUTO_JOIN,
    ),
    (
        "/config read-bots",
        "With Manage Server, use Vozen TTS /config read-bots active:true to allow messages from other bots and webhooks through the bot-message filter, or /config read-bots active:false to block them by default. Read bots/webhooks is off by default and shown in /config show. The message must still meet the normal TTS reading conditions, and a channel profile can override the server setting for reading. Give both exact boolean examples.",
    ),
    (
        "/config voice-channel-reading",
        "With Manage Server, use Vozen TTS /config voice-channel-reading active:true to enable reading the voice channel's text chat or /config voice-channel-reading active:false to turn it off. The active option is required. This is on by default and is shown as Text-in-voice in /config show. To test it, share a voice channel with the bot using /join if needed and send a short regular message in that voice channel's own chat. If distinguishing the two modes, explain that the configured server text channel has a separate setting. Keep Text-in-voice verbatim.",
    ),
    (
        "/config anti-spam",
        "With Manage Server, use /config anti-spam active:true to skip reading spam such as heavy word repetition or the same long message posted repeatedly. Use /config anti-spam active:false to turn the filter off. It affects spoken reading. For a per-person messages-per-minute limit, use the separate /config rate-limit. Use /config show to check Anti-spam.",
    ),
    (
        "/config streaks",
        "Use Vozen TTS /config streaks active:false to turn off daily streak notices and /config streaks active:true to turn them on. Discord Manage Server permission is required. Include both exact commands and explain that Vozen keeps counting streaks, which can be viewed with /top-speakers.",
    ),
    (
        "/config soundboard",
        "With Manage Server, use /config soundboard active:true to enable /sound, or /config soundboard active:false to disable it. The active option is required. Use /config show to check Soundboard (/sound) in this server.",
    ),
    (
        "/config vote-reminders",
        "With Manage Server, use Vozen TTS /config vote-reminders active:false to stop automatic Top.gg vote and Vozen Support notices, or /config vote-reminders active:true to allow those occasional notices in the configured TTS text channel. This setting is off by default. Enabling it does not post a notice immediately. Give both exact boolean examples.",
    ),
    (
        "/config greet",
        "With Manage Server, use /config greet active:true to greet people by name when they join the voice channel, or /config greet active:false to turn the greeting off. The active option is required. Use /config show to check Greet on join. To change only the language, use /config greet-language.",
    ),
    (
        "/config greet-language",
        TTS_GREETING_LANGUAGE,
    ),
    (
        "/config default-voice",
        "With Manage Server, use Vozen TTS /config default-voice and choose a supported Piper voice in the required model option. This sets a server fallback for members without a personal voice. Check Default voice in /config show. Keep model verbatim and do not suggest that the server fallback replaces saved personal voices.",
    ),
    (
        "/config language",
        "With Manage Server, use /config language with the required locale option to change the Vozen TTS interface for this server. For Portuguese, use exactly /config language locale:pt. This changes the bot's replies. A member uses /voice browse and /voice set to choose their spoken voice.",
    ),
    (
        "/config show",
        "With Manage Server, run Vozen TTS /config show without options to privately check the server's current settings, including the TTS channel, Auto-read, Auto-join and character limit. It only reads settings. Do not claim to know the values already.",
    ),
    (
        "/config reset",
        "Explain that Vozen TTS /config reset takes no options, requires Manage Server, and acts immediately without a confirmation screen. It restores the current server settings to defaults and deletes that server’s saved translation mappings and member translation preferences. Name both effects, including the translation preferences. To inspect settings without changes, use /config show.",
    ),
    (
        "/config block-word",
        "With Manage Server, use /config block-word add or /config block-word remove, each with the required word option of up to 60 characters. The list filters words from Vozen TTS message reading while the original Discord message stays visible. /config show displays the count of blocked words. Include both exact command names and keep word verbatim.",
    ),
    (
        "/config block-word add",
        "With Manage Server, use /config block-word add with the required word option (up to 60 characters) to filter that word from Vozen TTS message reading in this server. If a message has other readable words, they can still be spoken. The original text stays in Discord. Keep word verbatim and do not ask for the actual blocked word.",
    ),
    (
        "/config block-word remove",
        "With Manage Server, use /config block-word remove and enter the exact saved entry in the required word option (up to 60 characters). This restores eligibility for future Vozen TTS message reading. Use /config show to check the blocked-word count after removal. Keep word verbatim and do not ask for the actual blocked word.",
    ),
    (
        "/setup",
        "With Manage Server, run /setup without options. In the private Vozen TTS wizard choose Use an existing chat, select the text channel, then choose Use this chat. Choose Create TTS Chat if you need a new channel. Cancel exits without saving reading settings.",
    ),
    (
        "/stats",
        "Give two short sentences. First, in Vozen TTS, run /stats without options with Manage Server for a private report including synthesis latency, voice reconnections, server count and uptime. Second, name /bot-stats as the public summary.",
    ),
    ("/uptime", "/uptime: How long Vozen has been online."),
    (
        "/bot-stats",
        "/bot-stats: Public Vozen stats: servers, voice sessions, uptime.",
    ),
    (
        "/game",
        "Vozen TTS offers minigames in text or voice. Use /game list for the available games and /game play to open the picker. /game stop ends an active game. /game stats shows your own game stats and /game leaderboard shows the server ranking.",
    ),
    ("/game play", "Run Vozen TTS /game play without options. Choose a game such as Hangman, select Piper if desired, and select Start game. Hangman can be played in text outside voice. Follow the game instructions in the thread or channel where the board appears. If there is no board, the starter or someone with Manage Server can run /game stop, then retry where Vozen TTS can post messages."),
    ("/game stop", "The person who started the game, or someone with Manage Server, can run /game stop without options to end the current game. A second /game stop reports that no game is running."),
    ("/game list", "Run Vozen TTS /game list without options to see the minigames. Use /game play to open the game picker after choosing."),
    (
        "/game leaderboard",
        "Run Vozen TTS /game leaderboard without options to see this server's game ranking. Use /game stats to see your own game stats.",
    ),
    ("/game stats", "Run Vozen TTS /game stats without options to view your own game stats. Use /game leaderboard for the server ranking."),
    (
        "/pronunciation",
        "Vozen TTS /pronunciation affects only your messages. There are 3 personal entries on Free and 50 with personal Vozen Plus or server Vozen Premium. Keep the exact plan names Vozen Plus and Vozen Premium, and do not call the personal plan Premium. Run /pronunciation list without options to see your entries and your current limit. Use /pronunciation add to add or edit, or /pronunciation remove with term. Do not assume the user's plan.",
    ),
    (
        "/pronunciation add",
        "Explain that /pronunciation add changes how Vozen reads your own messages. State both limits: term is the written word (100 characters), and say is how to read it (200 characters). Supply both options directly, or run the command with either option missing to open the form and fill in both fields.",
    ),
    (
        "/pronunciation remove",
        "/pronunciation remove: Remove one of your personal pronunciations. Options: term — The word to remove — pick from your saved pronunciations (required).",
    ),
    (
        "/pronunciation list",
        "Run /pronunciation list without options to see your own saved pronunciation entries and current limit in a private reply.",
    ),
    (
        "/server-pronunciation",
        "Explain that /server-pronunciation manages shared pronunciations for everyone in this server, with Manage Server permission. Give all three exact commands: /server-pronunciation list without options shows shared entries and the current limit; /server-pronunciation add adds or edits one; /server-pronunciation remove removes one. Give the shared limit: 3 in a Free server, even if the person has personal Vozen Plus, or 50 in a server with Vozen Premium. Personal Plus can raise the member's own limit but does not raise the shared server limit. Do not assume the account's plan.",
    ),
    (
        "/server-pronunciation add",
        "Explain that /server-pronunciation add changes how Vozen reads a word for everyone in the server and requires Manage Server. State both limits: term is the written word (100 characters), and say is how to read it (200 characters). Supply both options directly, or run the command with either option missing to open the form and fill in both fields.",
    ),
    (
        "/server-pronunciation remove",
        "/server-pronunciation remove: Remove one of the server pronunciations. Options: term — The word to remove — pick from the server's pronunciations (required). Discord permission: Manage Server.",
    ),
    (
        "/server-pronunciation list",
        "With Manage Server, run /server-pronunciation list without options to see the pronunciations configured for everyone on this server and the current shared limit in a private reply.",
    ),
    (
        "/randomizer",
        "Use /randomizer to pick an option at random. Both language and engine are required. Choose Google or Piper, or Kokoro if available with Premium. Give this exact example: /randomizer language:English engine:Piper options:red, blue. The options field uses 2 to 50 non-empty comma-separated choices and allows 1000 characters total. Extra entries after the first 50 are ignored. If options and amount are both filled in, the options list takes precedence. For a two-choice form, use /randomizer language:English engine:Piper amount:2 and leave options empty. The form has at most 120 characters per choice. The amount field supports 2 to 5. Alternatively, leave options and amount blank and select 2 to 5 from the private menu. The text result works outside voice. To hear it, join a voice channel, run /join and repeat /randomizer.",
    ),
    (
        "Speak",
        "Join a Discord voice channel and run /join to bring Vozen TTS into the same call. Open the selected text message's context menu and choose Apps > Vozen TTS > Speak. The bot replies privately when it queues the text.",
    ),
    (
        "Translate",
        "For text already in Discord, open the selected message's context menu and choose Apps > Vozen TTS > Translate. The translation is shown privately and a translation provider must be configured. This action works outside a voice call. Keep the exact menu path and do not ask the user to paste the message.",
    ),
    (
        "Transcribe voice message",
        "Use Apps > Vozen TTS > Transcribe voice message on a message with a supported Discord audio attachment. The transcript is shown privately. The no supported audio attachment error means to select a message with compatible Discord-hosted audio. In Vozen TTS, Free limits are 8 MiB and 60 seconds per audio attachment. Premium user or server limits are 20 MiB and 120 seconds. When asked about plans or limits, give both exact limits and explain that attachments work on Free. Live calls use the separate /transcribe command, and starting a live session requires Premium access and consent from the speakers. Do not assume the user has Premium.",
    ),
    (
        "/redeem",
        "Use Vozen TTS /redeem and enter the gift code only in the required Discord option named code. The private response says whether it was redeemed. Do not ask for a code or include a template. If the gift grants a Premium server pass, assigning a seat uses /premium activate separately. Include the literal option name code and tell the user to keep the gift code out of the ticket.",
    ),
];
