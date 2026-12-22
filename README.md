# Graft

A Rust implementation of the GNU stow utility for managing dotfiles.

## Overview

`graft` is a symlink farm manager which takes separate packages of software and/or data located in separate directories
on the filesystem and makes them appear to be installed in the same place. It is primarily used for managing dotfiles,
allowing you to keep your configuration files in a central repository while symlinking them to their expected locations
(e.g., in your home directory).

### Features

- **Stow**: Create symlinks for a package.
- **Delete**: Remove symlinks for a package.
- **Restow**: Refresh symlinks (delete followed by stow).
- **List**: List all available packages and their stow status.
- **Simulation Mode**: See what would happen without making any changes.
- **Folding/Unfolding**: Supports directory folding similar to GNU Stow (can be disabled).
- **Ignore/Override**: Regex-based ignore and override patterns.
- **Customizable**: Configurable via TOML and ignore files.
- **Cross-Platform**: Supports Windows, macOS, and Linux.
- **Color Support**: Supports ANSI color codes for better readability.

## Setup

### Requirements

- **Rust**: Latest stable release

### From Crates IO

1. Install this package from creates IO by running the following command:

   ```bash
   cargo install graftfs --locked
   ```

2. The binary will now be in your path and you can run the command as follows:

   ```bash
   graft [OPTIONS] [COMMAND]
   ```

### From Source

1. **Clone the repository**:

   ```bash
   git clone https://github.com/ChrisTisdale/graftfs.git
   cd graftfs
   ```

2. **Build the project**:

   ```bash
   cargo build --release
   ```

3. The binary will be available at `target/release/graft`.

### Running with Cargo

You can also run the application directly using Cargo:

```bash
cargo run --package graftfs -- [OPTIONS] [COMMAND]
```

## Usage

```bash
graft [OPTIONS] [COMMAND]
```

## Tests

Run the test suite using Cargo:

```bash
cargo test
```

## Completions

Completions are available as an optional feature. To enable completions, run:

```bash
cargo install graftfs --locked --features completions
```

### Configuring completions

#### Fish

Configure fish completions by adding the following to your `~/.config/fish/config.fish` file:

```bash
graft completions fish | source
```

#### Zsh

Configure zsh completions by adding the following to your `~/.zshrc` file:

```bash
eval "$(graft completions zsh)"
```

#### Bash

Configure bash completions by adding the following to your `~/.bashrc` file:

```bash
eval "$(graft completions bash)"
```

#### PowerShell

Configure PowerShell completions by adding the following to your `$PROFILE` file:

```powershell
graft completions powershell | Out-String | Invoke-Expression
```

#### Nushell

Nushell support can be enabled by enabling the nushell feature flag. To enable nushell support you need to install graft
with the following command:

```bash
cargo install graftfs --feature nushell --locked
```

Configure Nushell completions by adding the following to your `~/.config/nushell/config.nu` file:

```nu
graft completions nu | save -f ($nu.default-config-dir | path join graft.nu)
```

Then in your config.nu

```nu
source graft.nu
```

## Configuration

`graft` can be configured using a `.graft.toml` file. It looks for this file in the current working directory. The
global `graft` configuration file `config.toml` can also be used. It looks for this file in the user's configuration
directory. The file is in TOML format.

Example `config.toml`:

```toml
version = 2

[ignored]
file = ".graft-ignore"
comment = '#'

[overrides]
file = ".graft-overrides"
comment = '#'

[logging]
level = "info"
stream = "stderr"
format = "compact"
logging_path = "path/to/logs"
file = "graft.log"
rotation = "daily"
tracing_span = "Enter | Close | Exit"
max_log_files = 5
color_support = true

[color]
enabled = true

[color.link]
link = "green"
colon = "white"
source = "yellow"
arrow = "blue"
target = "magenta"

[color.unlink]
unlink = "red"
colon = "white"
target = "magenta"

[color.list]
link = "cyan"
colon = "white"
source = "yellow"
arrow = "blue"
target = "magenta"

[color.remove]
remove = "red"
colon = "white"
target = "magenta"

[color.create]
create = "green"
colon = "white"
target = "magenta"

[color.move]
move = "green"
colon = "white"
source = "yellow"
arrow = "blue"
target = "magenta"

[color.simulation]
note = "yellow"
colon = "yellow"
text = "yellow"

[stow]
linking_strategy = "short"
regex_strategy = "rust"
matching_strategy = "combined"
conflict_strategy = "stop"
folder_conflict_strategy = "merge"
printing_enabled = false
```

### Version 2 Configuration Options

- `version`: The configuration format version (default: `2`). Set to `2` for Version 2.

#### Version 2 Ignored

- `file`: The name of the ignored file (default: `.graft-ignore`)
- `comment`: The comment character used in the ignored file (default: '#')

#### Version 2 Overrides

- `file`: The name of the override file (default: `.graft-overrides`)
- `comment`: The comment character used in the override file (default: '#')

#### Version 2 Logging

- `level`: The logging level (default: 'warn')
  - Possible values: 'off', 'error', 'warn', 'info', 'debug', 'trace'
- `stream`: The stream to write to when logging to the console (default: 'stderr')
  - Possible values: 'stdout', 'stderr'
- `format`: The log format (default: 'compact')
  - Possible values: 'compact', 'pretty', 'json'
- `logging_path`: The path to the log file. When no file is provided, the logging will output to stderr (default: None)
- `file`: The name of the log file when `logging_path` is configured (default: 'graft.log')
- `rotation`: The log rotation mode (default: 'daily')
  - Possible values: 'daily', 'hourly'
- `tracing_span`: The tracing span type to use (default: 'Enter | Close | Exit')
  - Possible values that can be combined together using '|': 'New', 'Enter', 'Close', 'Exit'
  - Possible single values: 'None', 'New', 'Enter', 'Close', 'Exit', 'All'
  - 'All' includes all possible tracing spans
  - 'None' removes all tracing spans
- `max_log_files`: The maximum number of log files to keep (default: 5)
- `color_support`: Whether to enable color support in logs (default: true)

#### Version 2 Color

- `enabled`: Whether to enable color support in logs (default: true)

Colors can be specified as either a string (e.g., 'Green') or a hex code (e.g., '#00FF00').

##### Version 2 Link (`[color.link]`)

- `link`: The color of the link text (default: '#A6DA95').
- `colon`: The color of the colon text (default: 'reset').
- `source`: The color of the source text (default: '#EED49F').
- `arrow`: The color of the arrow text (default: '#8AADF4').
- `target`: The color of the target text (default: '#F5BDE6').

##### Version 2 Unlink (`[color.unlink]`)

- `unlink`: The color of the unlink text (default: '#ED8796').
- `colon`: The color of the colon text (default: 'reset').
- `target`: The color of the target text (default: '#F5BDE6').

##### Version 2 List (`[color.list]`)

- `link`: The color of the list text (default: '#91D7E3').
- `colon`: The color of the colon text (default: 'reset').
- `source`: The color of the source text (default: '#EED49F').
- `arrow`: The color of the arrow text (default: '#8AADF4').
- `target`: The color of the target text (default: '#F5BDE6').

##### Version 2 Remove (`[color.remove]`)

- `remove`: The color of the remove text (default: '#ED8796').
- `colon`: The color of the colon text (default: 'reset').
- `target`: The color of the target text (default: '#F5BDE6').

##### Version 2 Create (`[color.create]`)

- `create`: The color of the create text (default: '#A6DA95').
- `colon`: The color of the colon text (default: 'reset').
- `target`: The color of the target text (default: '#F5BDE6').

##### Version 2 Move (`[color.move]`)

- `move`: The color of the move text (default: '#A6DA95').
- `colon`: The color of the colon text (default: 'reset').
- `source`: The color of the source text (default: '#EED49F').
- `arrow`: The color of the arrow text (default: '#8AADF4').
- `target`: The color of the target text (default: '#F5BDE6').

##### Version 2 Simulation (`[color.simulation]`)

- `note`: The color of the note text (default: '#F5A97F').
- `colon`: The color of the colon text (default: '#F5A97F').
- `text`: The color of the simulation text (default: '#F5A97F').

#### Version 2 Stow

- `linking_strategy`: The linking strategy to use when stowing files (default: 'short')
  - Possible values: 'short', 'full'
- `regex_strategy`: The regex strategy to use when checking against ignored and overridden files for stowing (default:
  'rust')
  - Possible values: 'rust', 'pcre2'
- `matching_strategy`: The matching strategy to use when evaluating the ignored and overridden files for stowing
  (default: 'combined')
  - Possible values: 'combined', 'individual'
- `conflict_strategy`: The conflict strategy to use when evaluating file conflicts (default: 'stop')
  - Possible values: 'stop', 'skip', 'adopt', 'replace'
- `folder_conflict_strategy`: The strategy to use when a folder in the package already exists as a folder in the target
  (default: 'merge'). `conflict_strategy` does not apply to this case.
  - Possible values: 'merge', 'replace', 'adopt'
  - 'merge' keeps the existing folder and stows the items inside it
  - 'replace' removes the existing folder and links to the package folder. Files that are in both are replaced by the
    package version. If the folder has anything that is not in the package, it is merged instead so nothing is lost
  - 'adopt' replaces the package folder with the contents of the existing folder, then links to it. Files that are only
    in the package folder are deleted, except for ignored files. This only applies to folders that match an override
    pattern, for example `--folder-conflict-strategy adopt --override '.*/\.config/nvim'`, so shared folders like
    `~/.config` are not moved into a package. Folders with links to other locations are merged instead
  - 'replace' and 'adopt' have no effect with `--no-folding`
- `printing_enabled`: Whether to enable printing detailed information for stowing or unstowing.

### Version 1 Configuration Options

- `version`: The configuration format version (default: `2`). Set to `1` for Version 1.

#### Version 1 Ignored

- `file`: The name of the ignored file (default: `.graft-ignore`)
- `comment`: The comment character used in the ignored file (default: '#')

#### Version 1 Overrides

- `file`: The name of the override file (default: `.graft-override`)
- `comment`: The comment character used in the override file (default: '#')

#### Version 1 Logging

- `level`: The logging level (default: 'warn')
  - Possible values: 'off', 'error', 'warn', 'info', 'debug', 'trace'
- `stream`: The stream to write to when logging to the console (default: 'stderr')
  - Possible values: 'stdout', 'stderr'
- `format`: The log format (default: 'Compact')
  - Possible values: 'compact', 'pretty', 'json'
- `logging_path`: The path to the log file. When no file is provided, the logging will output to sterr (default: None)
- `rotation`: The log rotation mode (default: Daily)
  - Possible values: 'daily', 'hourly'
- `tracing_span`: The tracing span type to use (default: 'Enter | Close | Exit')
  - Possible values that can be combined together using '|': 'New', 'Enter', 'Close', 'Exit'
  - Possible single values: 'None', 'New', 'Enter', 'Close', 'Exit', 'All'
  - 'All' includes all possible tracing spans
  - 'None' removes all tracing spans
- `max_log_files`: The maximum number of log files to keep (default: None)
- `color_support`: Whether to enable color support in logs (default: True)

#### Version 1 Color

- `enabled`: Whether to enable color support in logs (default: True)
- `link`: The color of the link text (default: '#A6DA95').
  - Colors can be specified as either a string (e.g., 'Green') or a hex code (e.g., '#00FF00').
- `unlink`: The color of the unlink text (default: '#ED8796').
  - Colors can be specified as either a string (e.g., 'Red') or a hex code (e.g., '#FF0000').
- `list`: The color of the list text (default: '#91D7E3')
  - Colors can be specified as either a string (e.g., 'Cyan') or a hex code (e.g., '#00FFFF').
- `remove`: The color of the remove text (default: '#ED8796')
  - Colors can be specified as either a string (e.g., 'Red') or a hex code (e.g., '#FF0000').
- `create`: The color of the create text (default: '#A6DA95')
  - Colors can be specified as either a string (e.g., 'Green') or a hex code (e.g., '#00FF00').
- `arrow`: The color of the arrow text (default: '#8AADF4')
  - Colors can be specified as either a string (e.g., 'Blue') or a hex code (e.g., '#0000FF').
- `source`: The color of the source text (default: '#EED49F')
  - Colors can be specified as either a string (e.g., 'Yellow') or a hex code (e.g., '#FFFF00').
- `target`: The color of the target text (default: '#F5BDE6')
  - Colors can be specified as either a string (e.g., 'Magenta') or a hex code (e.g., '#FF00FF').
- `note`: The color of the note text (default: '')
  - Colors can be specified as either a string (e.g., 'Yellow') or a hex code (e.g., '#FFFF00')
- `colon`: The color of the colon text (default: '')
  - Colors can be specified as either a string (e.g., 'Yellow') or a hex code (e.g., '#FFFF00')
- `simulation`: The color of the simulation text (default: '')
  - Colors can be specified as either a string (e.g., 'Yellow') or a hex code (e.g., '#FFFF00')

#### Version 1 Stow

- `linking_strategy`: The linking strategy to use when stowing files (default: 'short')
  - Possible values: 'short', 'full'
- `regex_strategy`: The regex strategy to use when checking against ignored and overriden files for stowing (default:
  'rust')
  - Possible values: 'rust', 'pcre2'
- `matching_strategy`: The matching strategy to use when evaluating the ignored and overriden files for stowing
  (default: 'combined')
  - Possible values: 'combined', 'individual'
- `printing_enable`: Whether to enable printing detailed information for stowing or unstowing.
- `conflict_strategy`: The conflict strategy to use when evaluating file conflicts (default: 'stop')
  - Possible values: 'stop', 'skip', 'adopt', 'replace'
- `folder_conflict_strategy`: The strategy to use when a folder in the package already exists as a folder in the target
  (default: 'merge'). `conflict_strategy` does not apply to this case.
  - Possible values: 'merge', 'replace', 'adopt'
  - 'merge' keeps the existing folder and stows the items inside it
  - 'replace' removes the existing folder and links to the package folder. Files that are in both are replaced by the
    package version. If the folder has anything that is not in the package, it is merged instead so nothing is lost
  - 'adopt' replaces the package folder with the contents of the existing folder, then links to it. Files that are only
    in the package folder are deleted, except for ignored files. This only applies to folders that match an override
    pattern, for example `--folder-conflict-strategy adopt --override '.*/\.config/nvim'`, so shared folders like
    `~/.config` are not moved into a package. Folders with links to other locations are merged instead
  - 'replace' and 'adopt' have no effect with `--no-folding`
- `printing_enabled`: Whether to enable printing detailed information for stowing or unstowing.

### Configuration Location

#### MacOS

On MacOS, the configuration files will be located in the following locations:

- IF GRAFT_CONFIG_DIR is set, `$GRAFT_CONFIG_DIR/config.toml`
- If XDG_CONFIG_HOME is set, `$XDG_CONFIG_HOME/graft/config.toml`
- If XDG_CONFIG_HOME is not set, `~/Library/Application Support/graft/config.toml`

#### Linux

On Linux, the configuration files will be located in the following locations:

- IF GRAFT_CONFIG_DIR is set, `$GRAFT_CONFIG_DIR/config.toml`
- If XDG_CONFIG_HOME is set, `$XDG_CONFIG_HOME/graft/config.toml`
- If XDG_CONFIG_HOME is not set, `~/.config/graft/config.toml`

#### Windows

On Windows, the configuration files will be located in the following locations:

- IF GRAFT_CONFIG_DIR is set, `%GRAFT_CONFIG_DIR%\config.toml`
- `%APPDATA%\graft\config.toml`

### Ignore Files

By default, `graft` looks for a `.graft-ignore` file to determine which files should be skipped during stowing. This
file supports regex patterns and comments starting with `#`.

## Notes

### Windows Support

For Windows, graftfs will require either enabling developer mode or running as an administrator. This is because graftfs
use symlinks which on Windows require admin privileges. For more information or how to not need admin access,
see [create-symbolic-links](https://learn.microsoft.com/en-us/previous-versions/windows/it-pro/windows-10/security/threat-protection/security-policy-settings/create-symbolic-links).
If you would like to enable developer mode,
see [enable-developer-mode](https://docs.microsoft.com/en-us/windows/apps/get-started/enable-your-device-for-development)
