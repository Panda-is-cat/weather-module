# 🦀 wthrr-the-weathercrab

[![][ci_shield]](https://github.com/ttytm/wthrr-the-weathercrab/actions/workflows/ci.yml?query=branch%3Amain)
[![][last_commit_shield]](https://github.com/ttytm/wthrr-the-weathercrab/commits/main)
[![][crates_io_shield]](https://crates.io/crates/wthrr)
[![][msrv_shield]](https://github.com/ttytm/wthrr-the-weathercrab)

<div align="center">

[![][preview]][preview]

</div>

`wthrr` lives in your terminal and her passion is meteorology.

If you spend time in the TUI, you'll have a little companion nearby who knows about the weather.

## Contents

- [How to use?](https://github.com/ttytm/wthrr-the-weathercrab#how-to-use)
- [Analysis commands](https://github.com/ttytm/wthrr-the-weathercrab#analysis-commands)
- [Showcase](https://github.com/ttytm/wthrr-the-weathercrab#showcase)
- [Config](https://github.com/ttytm/wthrr-the-weathercrab#config)
- [Installation](https://github.com/ttytm/wthrr-the-weathercrab#installation)
- [Outlook](https://github.com/ttytm/wthrr-the-weathercrab#outlook)
- [Credits](https://github.com/ttytm/wthrr-the-weathercrab#credits)

## How to use?

**Just call**

```
wthrr
```

Without having added an address or options, wthrr uses the [config](https://github.com/ttytm/wthrr-the-weathercrab#config) saved as default.<br>
If you haven't configured anything as default yet, wthrr can try to search for a weather station near you and save the searched location as default.

**It's always possible to specify an address.** E.g.,

```
wthrr melbourne
```

Depending on the place you are looking for, you might need to be more specific.
For example, the above call will get Melbourne in Australia. If you are aiming for Melbourne in the US, ask for `melbourne,florida`.
If the address contains spaces, separate them with a hyphen or enclose them in quotation marks (e.g., `new-york` or `"new york"`).

To search explicitly for a weather station in the vicinity, call

```
wthrr auto
```

As a final example, we instruct wthrr to use Fahrenheit and mph as units and add the hourly forecast for the day

```
wthrr -u f,mph -f d
```

### Find further usage parameters in the help information

```
> wthrr -h

Usage: wthrr [OPTIONS] [ADDRESS]

Arguments:
  [ADDRESS]
          Address to check the weather

Options:
  -f, --forecast <FORECAST,...>
          [e.g.: -f w,d] [possible values: disable, (w)eek, to(d)ay, (t)omorrow, mo, tu, we, th, fr, sa, su]
  -F, --historical-weather <%Y-%m-%d,...>
          [e.g.: -F 2021-12-31]
  -u, --units <UNIT,...>
          [e.g.: -u f,12h,in] [possible values: (c)elsius, (f)ahrenheit, kmh, mph, (kn)ots, ms, 12h, 24h, %, mm, (in)ch]
  -l, --language <LANGUAGE>
          Output language [e.g.: en_US]
  -s, --save
          Save the supplied values as default
  -r, --reset
          Wipe wthrr's configuration data
  -h, --help
          Print help
  -V, --version
          Print version
```

## Analysis commands

Besides the default view, wthrr has several subcommands. Plain `wthrr <ADDRESS> -f d` works as before.

| Command | What it does | Example |
| --- | --- | --- |
| `plan` | Splits the hourly forecast into blocks and scores activities (run, walk, cycle, laundry, stargazing, indoor, or your own) per block | `wthrr plan Berlin -a run,walk -d 3` |
| `vs` | Compares the daily forecast of two places | `wthrr vs Berlin Paris -d 5` |
| `where` | Ranks several places by their best activity window; places that fail to load are listed separately | `wthrr where Berlin Lisbon Oslo -a cycle` |
| `climate` | Monthly normals over a baseline period (default 1991–2020), the last 30 days against that normal, and heat or cold spells over the last year. Uses observed data from the Open-Meteo archive | `wthrr climate Berlin --from 1991 --to 2020` |
| `enso` | Latest ENSO state from NOAA CPC's Oceanic Niño Index, the recent seasons, and the most recent El Niño and La Niña episodes | `wthrr enso --last 12` |
| `serve` | Local JSON API for `plan` and `where` (see below) | `wthrr serve --port 8787` |
| `tui` | Interactive view with one tab per place. Buttons choose the days and models for the next refresh, `r` or Refresh reloads (needs a build with `--features tui`) | `cargo run --features tui -- tui Berlin Paris` |
| `tutorial` | Short lessons, one per module. Pick from a list or name a module. Nothing opens on first launch; this only runs when you call it | `wthrr tutorial plan` |
| `preset` | List, show, apply or save presets: named sets of `[analysis]` and `[tui]` settings (see below) | `wthrr preset apply minimal` |

Useful flags:

- `-m, --models best_match,icon_seamless` picks the Open-Meteo forecast models. The first one drives the blocks.
- `-u, --units f,mph,in` and `-l, --language zh_CN` work on every analysis subcommand. They apply to that run only and do not change the saved config.
- `plan --confidence` shows how well the models agree. This is agreement between models, not a probability that the forecast is right. It needs at least two models.
- Place names can be aliases from the `[places]` config table, for example `wthrr plan home`.

Analysis always uses metric values internally. Output is converted to the units in your config.

The analysis subcommands print in English or Simplified Chinese (any `zh` language tag, such as `zh_CN`). Other languages currently fall back to English. The strings live in `locales/fluent/en-US.ftl` and `locales/fluent/zh-CN.ftl`. If a file cannot be used, the built-in tables in `src/modules/commands/text.rs` take over, and a debug build prints a warning on the last line.

### Local JSON API

`wthrr serve` listens on `127.0.0.1:8787` by default. It answers GET requests:

- `/healthz` returns `{"ok": true}`.
- `/api/plan?place=Berlin&days=2&activity=run,walk` returns the plan for one place.
- `/api/where?places=Berlin,Paris&days=3&activity=cycle` returns the places ranked by their best window, and lists any that failed.

Errors return status 400 with `{"error": "..."}`. The API has no authentication, so only bind it to another address (`--bind`) on a network you trust.

## Showcase

|                                         |                                         |
| :-------------------------------------: | :-------------------------------------: |
|              **First Run**              |           **Hourly Forecast**           |
|       [![][first_run]][first_run]       | [![][hourly_forecast]][hourly_forecast] |
|            **Week Forecast**            |          **\*Terminal Colors**          |
| [![][weekly_forecast]][weekly_forecast] | [![][terminal_colors]][terminal_colors] |
|                                         |                                         |

<sup>\*Rendering and colors are influenced by the terminal used and its theme and font.<br>
E.g., the first of the above screenshots show wthrr in nvim(toggleterm) using kitty as terminal with a Dracula theme and JetBrainsMono Nerd font. The last screenshot shows wthrr in Yakuake/Konsole, also with a Dracula color scheme.</sup>

## Config

The address, units, default forecast and analysis settings can be saved as defaults by adding the `-s` flag to a run. This writes `wthrr.toml`. The file `wthrr.toml` in the repository is a commented sample that lists every option with its default. An existing `wthrr.ron` is still read and migrated to TOML on first load. The old file is left in place.

**Platform locations:**<br>
Lin: `~/.config/weathercrab/`<br>
Mac: `~/Library/Application Support/weathercrab/`<br>
Win: `%USERPROFILE%\\AppData\\Roaming\\weathercrab\\`

### Places

Give a short name to an address in `[places]`. The name then works wherever a place is accepted, including the plain `wthrr <ADDRESS>` call:

```toml
[places]
home = "1 Raffles Place, Singapore"
office = "Marina Bay, Singapore"
```

Names match ignoring case. An unknown name is looked up as a normal address.

### Custom activities

`[[analysis.activities]]` adds an activity, or changes or removes a built-in one with the same `id`:

```toml
# New activity. Only `id` is required; the rest falls back to these defaults.
[[analysis.activities]]
id = "kayak"
name = "Kayak"
daylight = "day"                 # "any" | "day" | "night"
min_duration_h = 1.0
forbid = ["Thunderstorm", "Rain"]
temp = { ideal = [15.0, 28.0], limit = [5.0, 35.0], weight = 0.6 }
wind = { ideal = [0.0, 15.0], limit = [0.0, 35.0], weight = 0.4 }

# Change a built-in activity.
[[analysis.activities]]
id = "run"
min_duration_h = 0.5

# Remove a built-in activity.
[[analysis.activities]]
id = "indoor"
disabled = true
```

For a metric, `ideal` is the range that scores 100, and the score falls to 0 at `limit`. The limits must satisfy `limit[0] <= ideal[0] <= ideal[1] <= limit[1]`.

### Presets

A preset is a named set of `[analysis]` and `[tui]` settings. Two presets ship with wthrr:

- `minimal`: one forecast model, the plain theme, and only the days and refresh buttons.
- `full`: three forecast models, the default theme, and every button on with more options.

```sh
wthrr preset list                  # built-in and saved presets
wthrr preset show minimal          # print a preset
wthrr preset apply full            # write it into wthrr.toml
wthrr preset save mine             # save the current analysis and tui settings as "mine"
```

Applying a preset changes only the keys it sets. Tables merge key by key. Lists are replaced, so a preset that sets `options` replaces the whole list. Your own presets are TOML files in the `presets/` folder next to `wthrr.toml`. A file with the same name as a built-in preset takes its place.

### Command aliases

`[aliases]` gives a command line a short name. Only the first word can be an alias, and built-in commands are never replaced:

```toml
[aliases]
morning = "plan home -d 1 -a run"
```

Then `wthrr morning` runs `wthrr plan home -d 1 -a run`. Words are split on spaces, so quote-free values only. Extra arguments after the alias are added to the end. An alias may name another alias, up to 8 steps.

### Terminal UI buttons

With `--features tui`, the buttons under the tables choose the parameters of the next refresh. Click Days or Models to step through their options, then click Refresh or press `r`:

```toml
[tui.buttons.days]
enabled = true
options = [1, 2, 3, 7, 16]          # each from 1 to 16

[tui.buttons.models]
enabled = true
options = [["best_match"], ["best_match", "icon_seamless"]]

[tui.buttons.refresh]
enabled = true                       # `r` works whether or not this button is shown
```

Set `enabled = false` to hide a button. Options that are not valid stop the UI with a message before it starts.

### Tutorial

`wthrr tutorial` opens a list of lessons, one per module. `wthrr tutorial climate` prints a single lesson. Each lesson gives the function and the principle of the module, plus its settings and examples where it has them. Nothing opens on first launch. The tutorial runs only when you call it.

## Installation

Use rusts package manger to install wthrr.

**From crates.io**

|             |                       |
| ----------- | --------------------- |
| **Version** | **Command**           |
| release     | `cargo install wthrr` |
|             |                       |
| development | _not available_       |
|             |                       |

**From git source**

|             |                                                                                   |
| ----------- | --------------------------------------------------------------------------------- |
| **Version** | **Command**                                                                       |
| release     | `cargo install --git https://github.com/ttytm/wthrr-the-weathercrab --tag v1.1.1` |
|             |                                                                                   |
| development | `cargo install --git https://github.com/ttytm/wthrr-the-weathercrab`              |
|             |                                                                                   |

**Requirements and alternative, platform-specific installation instructions can be found in [`INSTALL.md`](https://github.com/ttytm/wthrr-the-weathercrab/blob/main/INSTALL.md).**

> **Important**
> To display symbols correctly, the used terminal must be configured to use a NerdFont.

## Outlook

The [issues](https://github.com/ttytm/wthrr-the-weathercrab/issues) section lists some of the features that are being worked on.

Contributions like 🐛bug reports, ⭐️stars and 💡suggestions are welcome alike!

A simple changelog can be found on the [releases page](https://github.com/ttytm/wthrr-the-weathercrab/releases).

## Contributors

<a href="https://github.com/ttytm/wthrr-the-weathercrab/graphs/contributors">
  <img height='48' src="https://contrib.rocks/image?repo=ttytm/wthrr-the-weathercrab&columns=24" />
</a>

## Credits

- The app uses the open-source weather API for non-commercial use provided by [Open Meteo](https://open-meteo.com/en)

<br>

<!-- Images -->

[preview]: https://github.com/ttytm/wthrr-the-weathercrab/assets/34311583/58780205-816b-4cfd-95f8-9453e754eb94
[crates_io_shield]: https://img.shields.io/crates/v/wthrr?style=flat-square&color=DEA584
[ci_shield]: https://img.shields.io/github/actions/workflow/status/ttytm/wthrr-the-weathercrab/ci.yml?branch=main&style=flat-square
[last_commit_shield]: https://img.shields.io/github/last-commit/ttytm/wthrr-the-weathercrab?style=flat-square
[msrv_shield]: https://img.shields.io/badge/MSRV-1.74.0-DEA584?style=flat-square
[first_run]: https://user-images.githubusercontent.com/34311583/219735581-8036590f-8354-47fb-a31f-055be79c9229.png
[hourly_forecast]: https://user-images.githubusercontent.com/34311583/219735474-d8e2899d-c209-46d3-a5cd-bea4ed41ac3c.png
[weekly_forecast]: https://user-images.githubusercontent.com/34311583/219735452-9766d692-a79b-4a5a-a903-30a3339cc684.png
[terminal_colors]: https://user-images.githubusercontent.com/34311583/219735417-6376c599-4b90-4066-8808-d9bd8649ae64.png
