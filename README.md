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

<div align="center">

<img src="assets/screenshots/window.webp" width="880" alt="Colony's window: the categories in a sidebar, a search field, and one card per app with its icon, what it does, its platforms and whether it is installed">

</div>

[Project Colony](https://github.com/Project-Colony) makes small desktop programs,
each in its own repository. Colony brings them together in one window, next to
the applications already on your computer. You need no account.

<br>

**Find.** By category or by search. New apps show up by themselves.

<img src="assets/screenshots/find.webp" width="880" alt="A search for steam in Colony, with two of the results: each app has its icon, a description, its platforms and whether it is installed">

**Install.** Colony takes the file for your system. It checks the signature if the app has one.

<img src="assets/screenshots/page.webp" width="880" alt="The page of Grape in Colony, with its README and a button to download it">

**Update.** One app, or all of them at once. Colony updates itself too. If that fails, it keeps the version you had.

<img src="assets/screenshots/update.webp" width="880" alt="Two favourite apps in Colony: orCAL has an update from v0.4.5 to v0.4.6, Raven is up to date">

<br>

<div align="center">

### Fifty-nine palettes

<a href="docs/guide/themes.md"><img src="https://raw.githubusercontent.com/Project-Colony/.github/main/profile/assets/themes.svg" width="880" alt="The palettes of Colony, each drawn as a small planet in its own colours"></a>

The rest of the interface follows you too: text size, high contrast, a
dyslexia-friendly font, reduced motion, English and French.

</div>

## Installation

```sh
paru -S colony-bin
```

That is all on Arch Linux. Elsewhere, take the file for your system. There is no
installer, the file is the program.

[![Linux](https://img.shields.io/badge/Linux-download-c08a3e?style=for-the-badge)](https://github.com/Project-Colony/Colony/releases/latest/download/colony-linux)
[![Windows](https://img.shields.io/badge/Windows-download-c08a3e?style=for-the-badge)](https://github.com/Project-Colony/Colony/releases/latest/download/colony-windows.exe)
[![macOS](https://img.shields.io/badge/macOS-Apple%20Silicon-c08a3e?style=for-the-badge)](https://github.com/Project-Colony/Colony/releases/latest/download/colony-macos)
[![macOS](https://img.shields.io/badge/macOS-Intel-c08a3e?style=for-the-badge)](https://github.com/Project-Colony/Colony/releases/latest/download/colony-macos-x86)

<details>
<summary>Before the first start, and other ways to install</summary>

<br>

On Linux and macOS, make the file executable. macOS also has to forget that it
came from the internet:

```sh
chmod +x colony-linux && ./colony-linux
xattr -d com.apple.quarantine colony-macos    # on macOS only
```

The Linux file needs glibc 2.39 or newer: Ubuntu 24.04, Debian 13, Fedora 40 or
a later version.

`paru -S colony-git` builds the latest commit, and so does `cargo build --release`
in a clone, with Rust 1.100 or newer and a C compiler. An AUR install is updated
with `paru -Syu`. More in [Installing Colony](docs/guide/install.md).

</details>

## Documentation

[Tutorial](docs/guide/tutorial.md) | [Installing](docs/guide/install.md) | [Questions and problems](docs/guide/faq.md) | [Adding your app](CONTRIBUTING.md#adding-your-app-to-colony) | [Every page](docs/README.md)

## Code signing policy

Every release file is signed in CI with the key of the Project Colony
organisation, and Colony checks that signature before it updates itself. You can
[check a download yourself](docs/internals/release-signing.md#verifying-a-signature-by-hand).

<details>
<summary>What is signed, and what Colony accepts</summary>

<br>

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

</details>

## Privacy

Colony talks to GitHub and to no other server. It has no telemetry, no analytics
and no crash reporting.

<details>
<summary>What it asks GitHub for, and what stays on your machine</summary>

<br>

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

</details>

## License

[GPL-3.0-or-later](LICENSE) © 2026 Project Colony contributors. The embedded
fonts (JetBrains Mono Nerd Font, Font Awesome Free, OpenDyslexic) keep their own
license, the SIL Open Font License 1.1, whose text is
[next to each font](https://github.com/Project-Colony/Project-Colony-Resources/tree/main/crates/colony-ui/assets/fonts)
in colony-ui.
