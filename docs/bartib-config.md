# Bartib Config

Bartib can be configured over a configuration file.

## LOCATION

The location of the configuration file depends on operating system and can also be specified as command line argument (`-c`).

Default positions of the config are:

| Platform           | Path                                                 |
|--------------------|------------------------------------------------------|
| Linux              | $HOME/.config/bartib/config.json                     |
| macOS (untested)   | $HOME/Library/Application Support/bartib/config.json |
| Windows (untested) | $HOME\AppData\Roaming\bartib\config.json             |

More information on default config dir locations can be found [here](https://docs.rs/dirs/latest/dirs/fn.config_dir.html).

## CONFIGURATION OPTIONS

| Option | Example                          | Required | Description                                |
|--------|----------------------------------|----------|--------------------------------------------|
| `file` | `/home/myuser/activities.bartib` | ✅       | Location of log file for activities.       |
| `jira` | See below.                       |          | Configuration for bartib Jira Integration. |

### Jira

In order to allow Jira Integration, following options must be specified:
- `jira_server` - URL to Jira instance to be used.
- `jira_user` - Jira username (e. g. E-Mail).
- `jira_token` - Jira token.

