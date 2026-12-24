# Privacy

What Colony sends over the network, to whom and when, and what it keeps on your
machine. The [README](../../README.md#privacy) has the short version.

## What it sends

Colony talks to GitHub and to no other server. It has no telemetry, no analytics
and no crash reporting.

- At every start, automatically, and again when you press Refresh: it reads
  the Project-Colony catalog from the GitHub API (`api.github.com`): the
  organisation's repository list and, for each repository, its `colony.json`,
  README, licence, changelog and icon, plus its latest release when the manifest
  does not list its files.
- Update checks, automatically unless turned off (Preferences, General,
  "Check automatically", on by default) or when you press "Check for updates":
  it asks the GitHub API for the release of every installed app and the latest
  release of Colony itself. These requests name the repositories of the apps you
  have installed, so GitHub can see which Colony apps you use.
- When you press "What's new in {version}" on an app's page: it asks the
  GitHub API for that release, to show its notes.
- When you install or update an app, or update Colony: it looks the release
  up through the GitHub API, then downloads the release file and its `.sig`,
  `.meta` and `.meta.sig` from `github.com`, which serves them from GitHub's own
  download hosts.
- When you sign in with GitHub (optional): it uses GitHub's device flow
  (`github.com/login/device/code` and `github.com/login/oauth/access_token`,
  scope `read:user`), opens the verification page in your browser, and reads
  your user name from `api.github.com/user`. While you are signed in, your
  GitHub token is sent with the requests above, to GitHub only, to raise the API
  rate limit.

Requests carry a `Colony-Launcher/<version>` user agent. Beyond that, they tell GitHub only
which repositories and files are asked for (a download's file name shows your
platform) and, while you are signed in, which account is asking; nothing from
your settings or your files is sent. GitHub also sees what any web request shows
it, such as your IP address, under the
[GitHub General Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).
Links you click open in your web browser. The apps you install through Colony are
separate programs with their own behaviour.

## What stays on your machine

What Colony keeps, and nowhere else (Linux paths shown):

| Data | Where |
|---|---|
| Preferences and favourites | `~/.config/Colony/Colony/preferences/` |
| GitHub token, while you are signed in | the operating system's credential store: the macOS Keychain, the Windows Credential Manager, or the Secret Service on Linux (GNOME Keyring, KWallet). Only when that store is unavailable or does not give the token back, `~/.config/Colony/Colony/auth/github_token.json`, readable by your user alone (mode 600) |
| Catalog, READMEs, icons, HTTP and scan caches, update downloads | `~/.cache/Colony/Colony/` |
| Diagnostics log, rewritten at every start | `~/.local/share/Colony/Colony/colony.log` |
| Installed apps, with their version and signature markers | `~/.local/share/Colony/apps/<App>/` |
| Menu entries for installed apps (Linux only) | `~/.local/share/applications/colony-<app>.desktop` |

On Windows the same files live under `%LOCALAPPDATA%\Colony\`, and on macOS
under `~/Library/Application Support/Colony/` and `~/Library/Caches/Colony/`.
Signing out deletes the token from the credential store and the file. A
self-update replaces the Colony executable where it is installed and keeps the
previous one next to it with an `.old` extension.
