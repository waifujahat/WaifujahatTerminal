# Configuration

[Return to README](README.md)

## Settings

Use the Settings menu to select the application language and configure Appearance. Import a wallpaper or enter a six-digit hexadecimal theme color such as `#BC9AFF`. The appearance Default action restores the default wallpaper and theme color override; it is not a global reset of unrelated settings.

Settings are stored in `%APPDATA%\Waifujahat Terminal\settings.toml`. Use `--settings-path` to find the actual location, and back up your existing configuration before manual edits.

## Language

| Language | Value of `language` |
| --- | --- |
| English (United States) | `en-US` |
| Bahasa Indonesia | `id-ID` |
| 日本語 | `ja-JP` |
| 简体中文 | `zh-CN` |
| Español (España) | `es-ES` |

If the language is not set, English is used. Locale selection does not change shell commands, external output or operating-system messages. Unknown locale codes fall back to English; use a supported code for predictable behavior. Hindi and Arabic are not supported. Language-specific font rendering, layout and linguistic quality require separate validation.

## Appearance and session preferences

The following is an example, not a dump of the application defaults:

```toml
default_shell = "auto"
language = "en-US"
font_family = "Consolas"
font_size = 19.0
window_width = 1400
window_height = 800
theme_color = "#BC9AFF"
confirmation = true
restore_workspace = false
persistent_scrollback = false
```

| Setting | Meaning |
| --- | --- |
| `default_shell` | Local shell selection; `auto` uses the automatic profile |
| `language` | Application locale |
| `font_family`, `font_size` | Terminal typography |
| `window_width`, `window_height` | Startup window dimensions |
| `opacity` | Optional background opacity |
| `wallpaper` | Optional wallpaper file path |
| `theme_color` | Optional hexadecimal `#RRGGBB` theme-color override |
| `confirmation` | Command confirmation for supported shell integration |
| `restore_workspace` | Opt in to workspace recovery |
| `persistent_scrollback` | Opt in to saving terminal history to local storage |
| `scrollback` | Optional scrollback capacity |
| `default_ssh_profile`, `ssh_auto_connect` | Optional SSH startup preferences |

Omit optional appearance values to use application defaults. Use Settings to reset the wallpaper and theme override together. Do not commit your personal settings or SSH connection details.

## Command-line validation

After building the application from source, run these commands from the project directory in PowerShell:

```powershell
$terminal = ".\target\x86_64-pc-windows-msvc\debug\waifujahat-terminal.exe"
& $terminal --help
& $terminal --settings-path
& $terminal --init-settings
& $terminal --show-settings
& $terminal --validate-settings
& $terminal --list-shells
```

`--init-settings` initializes settings without overwriting an existing configuration. Validate after editing. Keep external command output and personal configuration separate from application-localized messages.

## Privacy

Persistent scrollback and workspace recovery are opt-in. Terminal output and connection metadata may be sensitive. Review local state before sharing it in bug reports. Do not include credentials, authentication details or private command history.

See [Security](SECURITY.md) for vulnerability reporting.
