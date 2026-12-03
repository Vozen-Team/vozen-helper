# Private ticket assistant

Run the updated Helper normally and the separate assistant from the same build with
`vozen-helper ticket-ai`. The assistant only accepts the Vozen support server.
Its Discord identity and OpenAI credentials are independent of the Helper.

1. Create a personally owned Discord application. Turn **Public Bot** off,
   disable User Install, enable **Message Content Intent**, and install the bot
   only in the support server. Use the `bot` scope with zero server-wide
   permissions and restrict its role from viewing unrelated channels where needed.
   The Helper grants access per new ticket, and the assistant refuses to start
   if its application is public or its guild list differs from the expected server.
2. Start the updated Helper with its existing database. Add
   `HELPER_TICKET_AI_USER_ID` with the assistant's bot user ID to the Helper
   environment to enable access for new tickets.
3. Install `deploy/ticket-ai-codex` as `/etc/vozen/ticket-ai-codex` (root-owned),
   using the pinned Codex binary and a dedicated mode-0700 session directory
   owned by the service user. The owner signs in with
   `sudo -u vozen /etc/vozen/ticket-ai-codex --device-login`.
   Store the Discord bot token with `deploy/set-ticket-ai-credentials.sh`.
   Give the service the same `HELPER_TICKET_AI_USER_ID` and `HELPER_DATABASE_URL`
   as the Helper, plus its own protected Discord token environment file.
   Load that same root-only environment file through systemd in the Helper
   service. Helper resolves the Staff role with its existing Discord access
   and authenticates the alert with the assistant bot token.
4. Open a ticket using synthetic text such as “Vozen não entra no canal de voz”.
   Check that the English opening notice appears, then send a follow-up in a
   different language and verify that the assistant replies in that language.
   Open a second ticket and claim it before submitting a question. Also verify
   that ordinary channels and old tickets receive no assistant reply.

The Helper informs the opener about OpenAI before enabling AI on the ticket.
The assistant classifies the opener's messages and detects language locally.
Short greetings have explicit language matches and ambiguous text can fall
back to English. Attachments and common sensitive markers are excluded from
public-topic routing. They trigger a fixed request for a short, non-sensitive
plain-text description, in the remembered ticket language when available.
The rejected text and attachment contents never enter that prompt; a pending
public command or field choice is retained. The `human:`
prefix stops AI for that ticket. GPT-6 Luna
receives only a fixed next support action and language, plus facts from the
[public Vozen TTS README](https://github.com/Vozen-Team/Vozen_TTS/blob/5b312594b899461ba6a961f86f1a40aa06a742be/README.md),
the [public command contract](https://github.com/Vozen-Team/Vozen_TTS/blob/5b312594b899461ba6a961f86f1a40aa06a742be/contracts/discord-commands.json),
the [Helper README](https://github.com/Vozen-Team/vozen-helper/blob/980db4f7c5b52a889c9555d7f2798764f34e9302/README.md),
and the public [Helper product guide](https://github.com/Vozen-Team/vozen-org/blob/cd1e97a6709376269bb9fa9b19904133737ae2cb/site/helper/index.html)
and [Music product guide](https://github.com/Vozen-Team/vozen-org/blob/cd1e97a6709376269bb9fa9b19904133737ae2cb/site/music/index.html).
The embedded command index uses the public TTS contract and the website's
[Helper and Music command listings](https://github.com/Vozen-Team/vozen-org/blob/cd1e97a6709376269bb9fa9b19904133737ae2cb/site/js/commands-v1.js).
Vozen Support giveaway participation and prize notices are reviewed against the
[public giveaway runtime](https://github.com/Vozen-Team/Vozen_TTS/blob/3df082de8d894d8794071fed7d11dede77bd9749/crates/vozen-runtime/src/giveaway_bot.rs).
Named commands select a published entry locally. A shared command can trigger
a product clarification before any product-specific instruction is given.
The prompt excludes ticket text, Discord IDs, history and attachments.
TTS reading and auto-join guides also use the public
[message admission policy](https://github.com/Vozen-Team/Vozen_TTS/blob/c1dd4a9530cc31b9d6d53020ee7ca905dcd0d16f/crates/vozen-discord/src/message_admission.rs),
[speech policy](https://github.com/Vozen-Team/Vozen_TTS/blob/c1dd4a9530cc31b9d6d53020ee7ca905dcd0d16f/crates/vozen-core/src/message_speech_policy.rs)
and [dashboard editor](https://github.com/Vozen-Team/Vozen_TTS/blob/c1dd4a9530cc31b9d6d53020ee7ca905dcd0d16f/site/js/dashboard-v8.js).
Queue-role and per-person rate guides use the public
[role admission](https://github.com/Vozen-Team/Vozen_TTS/blob/c1dd4a9530cc31b9d6d53020ee7ca905dcd0d16f/crates/vozen-core/src/lib.rs),
[bounded queue lanes](https://github.com/Vozen-Team/Vozen_TTS/blob/c1dd4a9530cc31b9d6d53020ee7ca905dcd0d16f/crates/vozen-core/src/play_queue.rs)
and [continuous rate refill](https://github.com/Vozen-Team/Vozen_TTS/blob/c1dd4a9530cc31b9d6d53020ee7ca905dcd0d16f/crates/vozen-core/src/rate_limiter.rs).
The Helper database records which steps were already covered in each ticket
as flags. Recent messages in an existing eligible ticket are checked locally
once for recognizable steps. The assistant hands the conversation back to
support when it has no new troubleshooting step to offer.
Codex runs with ChatGPT login, an ephemeral session, no inherited credentials,
and an isolated filesystem without the Helper database or private repositories.
Shell, web search and app integrations are disabled. The assistant replies
until the ticket is claimed, closed, or switched to human support. Claim and
delivery use a shared lock so a generated reply cannot begin sending after a
successful claim. Repeated
Discord events do not trigger another attempt. Usage is recorded per calendar month
(UTC), without a local monthly call ceiling, with three calls in flight. Provider
limits can still interrupt replies. Tickets remain available to staff if no reply can be sent.

To disable the feature, stop the assistant and remove `HELPER_TICKET_AI_USER_ID`
from the Helper environment. Remove the private application from the support server
if you also want to revoke its access to channels that were already created.
