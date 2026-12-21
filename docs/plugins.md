# Siderite server plugins

Choose a TOML file for commands, messages, rewards and region rules. Choose a [Rust plugin](#rust-plugins)
for state, custom gameplay or direct access to server hooks. Both run on a dedicated Siderite server.
Players can use the vanilla 26.3 client with the examples below. Java plugin JARs are unsupported.

## Build a server with plugin support

Install Git, [stable Rust](https://rustup.rs/) (1.95 or later) and a JDK 25 with `javac`.
On Windows, install the Visual Studio C++ build tools and Windows SDK if Rust asks for them.
Launch your own Minecraft Java Edition 26.3 once and have the matching vanilla server JAR ready.
Java is used to prepare the files. No Mojang files are distributed.

### Windows 11 setup

From the Siderite checkout, run these commands in PowerShell. The example uses a new server folder in your user directory.
Replace the JAR path with the location of your 26.3 server JAR.

```powershell
$server = Join-Path $HOME 'SideriteServer'
$bin = Join-Path $server 'bin'
.\install.ps1 -Prefix $server
& "$bin\horizon-prepare.exe" --prepare --root "$PWD" --server-jar "$HOME\Downloads\server.jar" --output "$server\resources"
```

Once preparation succeeds, run the setup wizard. Keep account verification on and add your
Minecraft name to the whitelist.

```powershell
Set-Location $server
.\bin\horizon-server.exe init
```

For a faster development build, add `-Profile fast` to the installer command.

On Linux and macOS, run `PREFIX="$HOME/SideriteServer" sh ./install.sh` from the checkout.
Use the same preparation and initialization steps with the binaries under `$HOME/SideriteServer/bin`.

## First plugin on Windows 11

The examples assume the server folder contains `server.toml`, `resources` and `bin`.

1. In PowerShell, open the **server folder** and create the starter.

   ```powershell
   Set-Location "$HOME\SideriteServer"
   .\bin\siderite-plugin.exe new hello
   .\bin\siderite-plugin.exe check
   .\bin\horizon-server.exe run
   ```

2. Join and type `/hello`. The plugin greets you by name. In the console, type `splugins`
   to list enabled TOML plugins in execution order.
3. Edit `plugins\hello.toml` in a text editor. Save as UTF-8. In a second terminal in the server
   folder, run `.\bin\siderite-plugin.exe check`. In the first terminal, type `splugins reload`.
   Try `/hello` again. The server refreshes command completions on the next tick.
4. To remove the plugin, move the file out of `plugins` or change its suffix to `.disabled`.
   Reload again. Keep the directory so you can add new plugins while the server is running.

Linux and macOS use `./bin/siderite-plugin new hello`, `./bin/siderite-plugin check`
and `./bin/horizon-server run`. Both CLI commands accept the plugin directory as a final argument.
`new` refuses to overwrite an existing file.

**Trust and backups.** Review every file before copying it into the server. An `action.run` entry
runs with **console authority**, even on a public command. Only administrators should be able
to write to this directory. Rust plugins and their build dependencies can access the host with
your account's privileges. Back up your world, plugins and configuration and test on a copy.

## Install an example

From a Siderite **source checkout**, copy just the features you want. Edit the region coordinates
before enabling a protected area. The examples are independent.

```powershell
$plugins = Join-Path $HOME 'SideriteServer\plugins'
New-Item -ItemType Directory -Force -Path $plugins | Out-Null
Copy-Item .\examples\plugins\welcome.toml $plugins
& "$HOME\SideriteServer\bin\siderite-plugin.exe" check $plugins
```

| Example | What to try |
| --- | --- |
| [welcome.toml](../examples/plugins/welcome.toml) | Join, type `/guide`, use `/kit` twice, then send `/notice Welcome!` at operator level 2. |
| [community.toml](../examples/plugins/community.toml) | Type `!help` for a private reply. Check the chat prefix and the advancement, dimension and level events. |
| [spawn.toml](../examples/plugins/spawn.toml) | Try mining and placing inside the spawn square. Deep diamond ore drops 10 XP outside the protected square. Positive XP gains in the Nether scale by 1.5. |

### Loading and recovery

- Without a `plugins/` directory at startup, the engine installs no rule callbacks or management
  commands. Create the directory and restart once to opt in. An empty directory is sufficient.
- Only regular top-level `*.toml` files up to 256 KiB each are read. File names are for people.
  The server uses `id` to resolve dependencies. All files are validated, including disabled ones.
- `splugins` and `splugins reload` require permission level 4. In chat, prefix them with `/`.
  The list covers TOML plugins. Native mods use the engine's separate mod inventory.
- A startup error stops loading before the world opens. Run `siderite-plugin check` to see the
  problem. A failed reload keeps every previous rule and cooldown. A successful reload replaces
  the whole rule set and clears cooldowns. It does not undo actions or replay startup and join events.
- The CLI checks syntax, fields, dependencies and TOML command conflicts. Only the running server
  knows the world, block registry, available commands and other mods. Use distinctive command names.
  Vanilla command names take precedence. Check action results and logs on a test server.

## TOML API 1

Use the following header once per file. Only `api`, `id` and `version` are required.

```toml
api = 1
id = "events"
version = "1.0.0"
enabled = true
priority = 0
requires = []
```

IDs, command names and aliases start with a lowercase ASCII letter and contain up to 64 lowercase
letters, digits, underscores or hyphens. The command `splugins` is reserved. Enabled IDs and
command names, including aliases, must be unique. For example, `requires = ["welcome"]` waits for
the enabled `welcome` plugin. Among ready plugins, higher priority runs first, then ascending ID.
Rules in one file run in declaration order within each section. Missing or cyclic dependencies
fail validation. Unknown fields also fail validation.

### Commands and actions

```toml
[[commands]]
name = "snack"
aliases = ["bread"]
permission = 0
cooldown_ticks = 1200
action.run = ["execute as {uuid} run give @s minecraft:bread 1"]
action.reply = "Here you go, {player}."

[[commands]]
name = "announceevent"
permission = 2
text = true
action.broadcast = "[Event] {text}"
```

`permission` is 0–4, default 0. The game parses commands and checks permissions. `text = true`
requires one trailing message. Otherwise the command has no arguments. Cooldowns use server ticks,
shared per player UUID across a command and its aliases. At 20 TPS, 1,200 ticks are one minute.
A player starts the cooldown on invocation. Console and other non-player sources have no cooldown.

For a command that expects a player, use `execute as {uuid} run give @s minecraft:bread 1`.
The outer command resolves the UUID as an entity. The inner command then accepts `@s` as its
player argument. A UUID directly after `give` fails the player-only argument check in this build.
For commands that need the player's location, add `at @s` before `run`.

Both `[[commands]]` and `[[events]]` take an action. Supply at least one effect.

| Effect | Behavior |
| --- | --- |
| `action.run` | Ordered array of console commands without leading slashes. The only substitution is the canonical player UUID in `{uuid}`. A failed line stops the action. Earlier changes remain. |
| `action.reply` | Send command feedback to the caller or a private system message to a connected event player. |
| `action.action_bar` | Show a message above the player's hotbar. An action using this field or `{uuid}` in a console line requires a player source. |
| `action.broadcast` | Send a system message to the server. A broadcast with `{text}` requires the server chat filter to allow the rendered line. |
| `action.log` | Write an informational line to the engine log. |

Effects run in table order. In messages, `{player}` is the account name, `{uuid}` the account ID,
`{text}` the original chat line or trailing argument, and `{value}` the event value below. Missing
values render as empty strings. Substituted text is never interpreted again. No user text, name
or event value is substituted into a console command. Avoid high-frequency actions on busy servers.

### Events and timers

```toml
[[events]]
on = "dimension"
value = "minecraft:the_end"
action.broadcast = "{player} entered the End."

[[events]]
on = "timer"
every_ticks = 6000
action.broadcast = "Remember to set your spawn point."
```

| `on` | When it runs | Optional exact `value` filter |
| --- | --- | --- |
| `start`, `stop` | Worlds are ready or teardown begins | None |
| `join`, `quit` | Player joined or left | None |
| `respawn`, `jump` | Player respawned or jumped | None |
| `death` | Player died | Death translation key, e.g. `death.attack.lava`, when available |
| `dimension` | Player changed dimensions | Destination resource ID |
| `level` | Experience level changed | New level as a string, e.g. `"30"` |
| `advancement` | Player completed an advancement | Advancement resource ID |
| `timer` | Every positive `every_ticks` server ticks since startup | None |

Only timers accept and require `every_ticks`. They follow server ticks, including across rule reloads.
`start`, `stop`, `timer` and `quit` cannot use `action.reply`, `action.action_bar` or run commands with `{uuid}`.
A quit message can still use the departing player's name. An action cannot trigger nested TOML actions
synchronously. Avoid command chains that cause later events to repeat indefinitely.

### Chat

```toml
[[chat]]
prefix = "!discord"
cancel = true
reply = "Ask staff for an invite."

[[chat]]
format = "[SMP] {text}"
```

`prefix` and `contains` match the original text case-sensitively. If specified together, both must
match. A rule without filters matches every chat message. Every matching `reply` goes to the sender.
The first matching `format` changes the message body. The game still supplies the sender's name.
`cancel = true` stops subsequent rules and suppresses the public message. Commands bypass these chat rules.

### Regions and experience

See [spawn.toml](../examples/plugins/spawn.toml) for all fields. `min` and `max` specify inclusive
integer X, Y, Z corners in one dimension. Omit `blocks` to match all blocks. Each matching denial
wins, including a denied second half of a door or bed. `message` is optional. These rules cover player
block breaks and entity placements, including some mobs. They do not cover explosions, pistons, fluids,
container access or administrative world edits. Test additional protections before relying on them.

The first applicable `break_xp` sets the block's experience drop (0–10,000). The first matching
`[[xp]]` rule scales positive player XP gains by `percent` (0–10,000), rounding down. Omit `dimension`
for all dimensions. Zero cancels the gain. Negative adjustments are untouched.

## Rust plugins

Use the source checkout, Python 3.11+ and the [server build prerequisites](#build-a-server-with-plugin-support).
The local SDK re-exports the engine API as `siderite_plugin_sdk::api`. The builder links all selected
crates into one custom engine. **Only build code you trust.** No marketplace, launcher or separate
published SDK is required.

```powershell
python tools/siderite_plugin.py new .local/my_mods/counter
python tools/siderite_plugin.py new .local/my_mods/votes
python tools/siderite_plugin.py bundle .local/my_mods/counter .local/my_mods/votes --out .local/custom-bin --profile fast
```

1. Edit each generated `src/lib.rs`. Keep the crate folder and package name paired, such as
   `counter` and `siderite_counter`. Use lowercase identifiers with underscores and a three-part
   Cargo version. The generated Cargo dependency points at this checkout. Keep that path valid
   if you move a plugin. Store your source in version control outside the ignored `.local` folder.
2. Run `bundle` with every plugin you want and a **fresh output directory**. Choose `dev` for
   debugging, `fast` for optimized iteration or `release` for deployment. Build on the target OS.
3. Stop the test server. Back up its existing engine and native packages. Deploy the new
   `horizon-engine.exe` and its matching `horizon-native-mods` folder together in the server's
   `bin` folder. Keep the supervisor and prepared resources. On Linux the executable is
   `horizon-engine`. Do not merge old and new package directories.
4. Start the server. Run `counter` twice in the console, then `votes`. The generated plugins have
   independent in-memory counters. They reset at restart. TOML plugins can run alongside them.

Rust changes require rebuilding and restarting. The normal installer replaces a custom engine.
Rebuild with the matching checkout after an update. Native plugins are recorded in the world mod
inventory. Keep the matching bundle with world backups. If prompted about missing mods, restore the
matching bundle before opening the world. The builder packages code-only server plugins with the
registries capability. It does not bundle client assets, mixins or new client registry entries.

### Authoring guide

Start with the [compiled counter template](../crates/siderite-plugin-sdk/templates/native.rs).
Keep `use siderite_plugin_sdk::api as mod_api` in scope. Implement `Default` and put
`#[mod_api::horizon_mod]` on one root `impl Hooks`. The macro exports the factory and subscribes
only to implemented hooks. To try a different behavior, add this method to the generated implementation.

```rust
fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerLoggedInEvent<'_>) {
    if let Some(player) = host.player(event.player) {
        let _ = player.tell(host, Text::literal(format!("Welcome, {}!", event.name)));
    }
}
```

Use the [hook catalog](../crates/horizon-mod-vocab/src/hooks/) and [host services](../crates/horizon-mod-vocab/src/host/)
to find the correct phase and return type. Keep game-thread callbacks short. Do not retain borrowed
events or hold locks across calls into the engine. Resolve player handles again after disconnects.

| Goal | Start here |
| --- | --- |
| Commands with typed arguments and permissions | [register_commands](../crates/horizon-mod-vocab/src/hooks/register_commands.rs) and [run_mod_command](../crates/horizon-mod-vocab/src/hooks/run_mod_command.rs) |
| Custom chat or moderation | [server_chat](../crates/horizon-mod-vocab/src/hooks/server_chat.rs) and [player_command](../crates/horizon-mod-vocab/src/hooks/player_command.rs) |
| Mining, placement and drops | [break_block](../crates/horizon-mod-vocab/src/hooks/break_block.rs) and [entity_place](../crates/horizon-mod-vocab/src/hooks/entity_place.rs) |
| Inventory, XP and player state | [player methods](../crates/horizon-mod-vocab/src/host/players.rs) |
| Combat and mobs | [living_death](../crates/horizon-mod-vocab/src/hooks/living_death.rs) and [mob_spawned](../crates/horizon-mod-vocab/src/hooks/mob_spawned.rs) |
| Timed work and world access | [server_tick](../crates/horizon-mod-vocab/src/hooks/server_tick.rs) and [level methods](../crates/horizon-mod-vocab/src/host/levels.rs) |
| Persistent configuration and data | [config_files and data_files](../crates/horizon-mod-vocab/src/host/config.rs) |

### Verify a build

From the checkout, run the SDK tests and validate the examples. The last command requires prepared
26.3 resources and the generated two-plugin bundle. It starts an isolated, loopback-only server with
a fresh world. For the login check, supply `--bots target/fast/horizon-bots.exe` if built.

```powershell
cargo test --locked -p siderite-plugin-sdk
cargo run --locked -p siderite-plugin-sdk -- check examples/plugins
python tools/siderite_plugin_smoke.py --engine .local/custom-bin/horizon-engine.exe --native counter votes
```

Pass `--resources` if your prepared resources are outside `.local/horizon-client/26.3`.
The [SDK tests](../crates/siderite-plugin-sdk/tests/plugins.rs) also show how to dispatch hooks against
a fake host without starting the game.
