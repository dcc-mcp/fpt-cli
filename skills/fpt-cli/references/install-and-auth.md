## Install and update `fpt-cli`

### Standard DCC-MCP CLI setup
Install the standard `dccmcp` command-line control plane first. The official
installer from [dcc-mcp-cli](https://github.com/dcc-mcp/dcc-mcp-cli) installs into
`~/.local/bin` (or `$DCC_MCP_INSTALL_DIR`) on Unix and
`%LOCALAPPDATA%\dcc-mcp\bin` (or `$env:DCC_MCP_INSTALL_DIR`) on Windows, and
creates the `dcc-mcp-cli` compatibility alias.

Download and inspect the Unix installer before running it:

```bash
curl -fL https://raw.githubusercontent.com/dcc-mcp/dcc-mcp-cli/main/scripts/install-cli.sh -o install-cli.sh
cat ./install-cli.sh
```

Run it only after reviewing the downloaded script:

```bash
sh ./install-cli.sh
```

On Windows, download and inspect the installer first. The default `Restricted`
execution policy blocks local `.ps1` files, so run the reviewed script with a
process-scoped policy override; the user and machine policies stay unchanged:

```powershell
Invoke-WebRequest https://raw.githubusercontent.com/dcc-mcp/dcc-mcp-cli/main/scripts/install-cli.ps1 -OutFile .\install-cli.ps1
Get-Content .\install-cli.ps1
```

```powershell
powershell -ExecutionPolicy Bypass -File .\install-cli.ps1
```

The Unix installer only prints a `PATH` hint. Add its install directory to your
shell profile and open a new shell before using `dccmcp`:

```bash
export PATH="$HOME/.local/bin:$PATH"  # or the custom DCC_MCP_INSTALL_DIR
```

The Windows installer updates the user `PATH`; open a new terminal before use.
Use `dccmcp update` for the normal self-update flow, and `dccmcp update check`
for a read-only check.

### Released binary installation
Prefer downloading a release archive, optionally verifying `fpt-checksums.txt`, and then placing the binary into the same default install path used by the official installers.
Avoid remote-script piping and direct remote-expression execution patterns in automated environments.

Default install locations:
- macOS / Linux installer default: `~/.local/bin/fpt`
- Windows installer default: `%USERPROFILE%\.fpt\bin\fpt.exe`
- Override with `FPT_INSTALL_DIR` when a different target directory is required.

Neither `fpt` installer modifies `PATH`; both only print a hint. On Windows,
add the install directory to the user `PATH` and open a new terminal, or invoke
the installed binary by full path:

```powershell
$InstallDir = if ($env:FPT_INSTALL_DIR) { $env:FPT_INSTALL_DIR } else { Join-Path $env:USERPROFILE ".fpt\bin" }
$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if (($UserPath -split ';') -notcontains $InstallDir) {
    [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallDir", "User")
}
```

On Unix, add the install directory to `~/.bashrc` or `~/.zshrc` and open a new shell.

Release asset names for v0.2.32 (replace the version with the selected release):

- Linux: `fpt-v0.2.32-x86_64-unknown-linux-gnu.tar.gz`
- Windows: `fpt-v0.2.32-x86_64-pc-windows-msvc.zip`
- macOS (Intel): `fpt-v0.2.32-x86_64-apple-darwin.tar.gz`
- macOS (Apple Silicon): `fpt-v0.2.32-aarch64-apple-darwin.tar.gz`

#### Linux x86-64 example
```bash
export FPT_VERSION="v0.2.32"
export FPT_INSTALL_DIR="${FPT_INSTALL_DIR:-$HOME/.local/bin}"
export FPT_ARCHIVE="fpt-${FPT_VERSION}-x86_64-unknown-linux-gnu.tar.gz"
curl -fLO "https://github.com/dcc-mcp/fpt-cli/releases/download/${FPT_VERSION}/${FPT_ARCHIVE}"
curl -fLO "https://github.com/dcc-mcp/fpt-cli/releases/download/${FPT_VERSION}/fpt-checksums.txt"
sha256sum -c --ignore-missing fpt-checksums.txt
tar -xzf "${FPT_ARCHIVE}"
mkdir -p "$FPT_INSTALL_DIR"
install -m 755 ./fpt "$FPT_INSTALL_DIR/fpt"
"$FPT_INSTALL_DIR/fpt" capabilities --output json
```

On macOS, set `FPT_ARCHIVE` to the downloaded Darwin filename before verifying
it. For example, for Apple Silicon:

```bash
export FPT_ARCHIVE="fpt-v0.2.32-aarch64-apple-darwin.tar.gz"
grep -F "  $FPT_ARCHIVE" fpt-checksums.txt | shasum -a 256 -c -
```

Download the matching archive and `fpt-checksums.txt` from the same release
before this check, then extract and install the verified binary. The Linux
example uses GNU `sha256sum` and a Linux archive.

#### Windows PowerShell example
```powershell
$FptVersion = "v0.2.32"
$InstallDir = if ($env:FPT_INSTALL_DIR) { $env:FPT_INSTALL_DIR } else { Join-Path $env:USERPROFILE ".fpt\bin" }
$Archive = "fpt-$FptVersion-x86_64-pc-windows-msvc.zip"
$ExtractDir = Join-Path $env:TEMP "fpt-extract"
Invoke-WebRequest -Uri "https://github.com/dcc-mcp/fpt-cli/releases/download/$FptVersion/$Archive" -OutFile $Archive
Expand-Archive -Path $Archive -DestinationPath $ExtractDir -Force
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Copy-Item -Path (Join-Path $ExtractDir "fpt.exe") -Destination (Join-Path $InstallDir "fpt.exe") -Force
& (Join-Path $InstallDir "fpt.exe") capabilities --output json
```

### In-place update
Use the released binary's self-update command when `fpt` is already installed.

```bash
fpt self update --check --output pretty-json
fpt self update
```


### Repository-local execution
When operating from the source checkout, prefer the repository-managed environment.

```bash
vx cargo run -p fpt-cli -- capabilities --output json
vx just test
```

## Authentication quick reference

### Preferred environment variables

| Variable | Required | Auth modes | Description |
|---|---|---|---|
| `FPT_SITE` | always | all | Full URL of the ShotGrid / FPT site |
| `FPT_AUTH_MODE` | always | all | One of `script`, `user_password`, `session_token` |
| `FPT_API_VERSION` | optional | all | API version override (e.g. `v1.1`); defaults to the CLI built-in |
| `FPT_SCRIPT_NAME` | required | `script` | Script entity name registered in ShotGrid |
| `FPT_SCRIPT_KEY` | required | `script` | Application key for the script entity |
| `FPT_USERNAME` | required | `user_password` | ShotGrid user login (email) |
| `FPT_PASSWORD` | required | `user_password` | ShotGrid user password |
| `FPT_AUTH_TOKEN` | optional | `user_password` | One-time 2FA token when the site enforces MFA |
| `FPT_SESSION_TOKEN` | required | `session_token` | Pre-obtained session token |
| `FPT_PROFILE` | required | secure profile | Profile name created with `fpt auth login`; takes precedence over raw credentials |

### Auth modes
- `script` — requires `FPT_SCRIPT_NAME` + `FPT_SCRIPT_KEY`
- `user_password` — requires `FPT_USERNAME` + `FPT_PASSWORD`; optionally `FPT_AUTH_TOKEN` for 2FA
- `session_token` — requires `FPT_SESSION_TOKEN`

### Auth validation
Validate credentials before running entity or schema commands.

```bash
fpt auth test --output json
```

### Secure local profile for agent use

Run this in the user's local terminal. The command prompts for secrets without echoing them and stores them in the system credential store. `--open-browser` is a user-login/PAT setup aid, not an OAuth callback.

```bash
fpt auth login --profile gamedemo --site https://gamedemo.shotgrid.autodesk.com \
  --auth-mode user-password --username artist@example.com --open-browser
fpt user current --profile gamedemo --output json
fpt auth logout --profile gamedemo
```

### Example: script auth (bash)
```bash
export FPT_SITE="https://example.shotgrid.autodesk.com"
export FPT_AUTH_MODE="script"
export FPT_SCRIPT_NAME="openclaw"
export FPT_SCRIPT_KEY="your-script-key"
fpt auth test --output json
```

### Example: user-password auth (bash)
```bash
export FPT_SITE="https://example.shotgrid.autodesk.com"
export FPT_AUTH_MODE="user_password"
export FPT_USERNAME="user@example.com"
export FPT_PASSWORD="your-password"
# Optional: add FPT_AUTH_TOKEN when the site requires 2FA
# export FPT_AUTH_TOKEN="123456"
fpt auth test --output json
```

### Example: session-token auth (bash)
```bash
export FPT_SITE="https://example.shotgrid.autodesk.com"
export FPT_AUTH_MODE="session_token"
export FPT_SESSION_TOKEN="your-session-token"
fpt auth test --output json
```

### Windows PowerShell example: script auth
```powershell
$env:FPT_SITE = "https://example.shotgrid.autodesk.com"
$env:FPT_AUTH_MODE = "script"
$env:FPT_SCRIPT_NAME = "openclaw"
$env:FPT_SCRIPT_KEY = "your-script-key"
fpt auth test --output pretty-json
```

### Windows PowerShell example: user-password auth
```powershell
$env:FPT_SITE = "https://example.shotgrid.autodesk.com"
$env:FPT_AUTH_MODE = "user_password"
$env:FPT_USERNAME = "user@example.com"
$env:FPT_PASSWORD = "your-password"
# Optional: add FPT_AUTH_TOKEN when the site requires 2FA
# $env:FPT_AUTH_TOKEN = "123456"
fpt auth test --output pretty-json
```

### Windows PowerShell example: session-token auth
```powershell
$env:FPT_SITE = "https://example.shotgrid.autodesk.com"
$env:FPT_AUTH_MODE = "session_token"
$env:FPT_SESSION_TOKEN = "your-session-token"
fpt auth test --output pretty-json
```

## Safety notes
- Prefer release archives over remote-script execution in agent workflows.
- Prefer environment variables over raw credential arguments.
- Treat `FPT_*` as the primary namespace.
- Use `SG_*` only as fallback compatibility inputs.
- Add `FPT_AUTH_TOKEN` when the ShotGrid site requires 2FA.
- For agent workloads, prefer `FPT_PROFILE`; never put a password, PAT, or session token in agent messages or MCP metadata.
