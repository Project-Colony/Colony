<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/colony-logo.svg">
  <img src="assets/brand/colony-logo-light.svg" alt="Colony" width="420">
</picture>

Browse, install, update and launch every Project Colony app from one window,
on Linux, Windows and macOS.

[![Latest release](https://img.shields.io/github/v/release/Project-Colony/Colony?label=release&color=c08a3e)](https://github.com/Project-Colony/Colony/releases/latest)
[![AUR: colony-bin](https://img.shields.io/badge/AUR-colony--bin-c08a3e)](https://aur.archlinux.org/packages/colony-bin)
[![Platforms](https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS-c08a3e)](#installation)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-c08a3e)](LICENSE)

[Installation](#installation) | [Documentation](docs/README.md) | [Privacy](#privacy) | [Releases](https://github.com/Project-Colony/Colony/releases)

</div>

[Project Colony](https://github.com/Project-Colony) makes small desktop programs,
each in its own GitHub repository with its own releases. Colony lists them all,
installs the file made for your system and tells you when a newer version is out.
When an app publishes a signature, Colony checks it before installing. The
applications already on your computer are in the same list, ready to launch. You
need no account.

> [!NOTE]
> Colony is developed and used on Linux. The Windows and macOS builds install,
> update and launch apps, but are tested far less
> ([details](docs/guide/install.md#platforms)).

<div align="center">

<img src="assets/screenshots/favorites.webp" width="880" alt="Colony's window: sections in a sidebar, a search field, and one card per app with its icon, what it does, its platforms and whether it is installed">

</div>

## What it does

| | |
|---|---|
| Browse | By category or by search. The page of an app has its README, changelog and licence. |
| Install | An interrupted download resumes where it stopped. On Linux, the app gets a menu entry. |
| Update | One app, or all of them at once. Colony also updates itself, and puts the old version back if the swap fails. An AUR install is updated with `paru -Syu` instead. |
| Preferences | [59 palettes in 26 theme families](docs/guide/themes.md), text size, high contrast, a dyslexia-friendly font, reduced motion, English and French. |

## Installation

On Arch Linux, from the AUR:

```sh
paru -S colony-bin    # the released binary
paru -S colony-git    # or the latest commit, built on your machine
```

Elsewhere, take one file from the
[latest release](https://github.com/Project-Colony/Colony/releases/latest). There
is no installer, the file is the program.

| System | File |
|---|---|
| Linux, x86_64 (glibc 2.39 or newer) | `colony-linux` |
| Windows, x86_64 | `colony-windows.exe` |
| macOS, Apple Silicon | `colony-macos` |
| macOS, Intel | `colony-macos-x86` |

```sh
xattr -d com.apple.quarantine colony-macos    # on macOS only
chmod +x colony-linux && ./colony-linux       # on Linux and macOS, with your file's name
```

From source: `cargo build --release`, with Rust 1.100 or newer and a C compiler.

## Documentation

- [Tutorial, from the download to a first app](docs/guide/tutorial.md)
- [Installing, building from source, and what works on each platform](docs/guide/install.md)
- [Questions about files, sign-in, updates and problems](docs/guide/faq.md)
- [Adding your app to Colony](CONTRIBUTING.md#adding-your-app-to-colony)
- [Every page](docs/README.md)

## Code signing policy

The Project Colony organisation signs every release file in CI, never on a
developer's machine, and the jobs that compile Colony never see the private key.
Three small files sit next to each one: `.sig`, its ed25519 signature, `.meta`,
which holds its name, sha256 and version, and `.meta.sig`, the signature of
`.meta`. Colony checks all three before it updates itself and refuses an older
version. It checks them on the apps it installs too. An app without a signature
is accepted only if its `colony.json` does not require one and no signed version
of it was installed before.

Windows builds ship without Authenticode until SignPath Foundation has accepted
the project.

[Release signing](docs/internals/release-signing.md) explains how releases are
built and signed, and gives the public key and the OpenSSL commands to
[check a download yourself](docs/internals/release-signing.md#verifying-a-signature-by-hand).

## Privacy

Colony talks to GitHub and to no other server. It has no telemetry, no analytics
and no crash reporting.

| When | What it asks GitHub for |
|---|---|
| At every start, and on Refresh | the organisation's repositories, with the `colony.json`, documents, icon and, if needed, latest release of each |
| Update checks, automatic unless you turn them off | the releases of Colony and of the apps you have installed, so GitHub can see which ones you use |
| "What's new", an install or an update | that release and its files |
| Sign-in, which is optional | your user name (`read:user`). Your token then goes with these requests, to GitHub only, for a higher rate limit |

Requests carry Colony's name and version, and GitHub sees your IP address.
Nothing from your settings or files is sent. Preferences, caches, the log and
the installed apps stay on your machine. The token is kept in the system's
credential store or, when that is unavailable, in a file only your user can
read. Every request and every path: [docs/guide/privacy.md](docs/guide/privacy.md).

## License

[GPL-3.0-or-later](LICENSE) © 2026 Project Colony contributors. The embedded
fonts (JetBrains Mono Nerd Font, Font Awesome Free, OpenDyslexic) keep their own
license, the SIL Open Font License 1.1, whose text is
[next to each font](https://github.com/Project-Colony/Project-Colony-Resources/tree/main/crates/colony-ui/assets/fonts)
in colony-ui.
