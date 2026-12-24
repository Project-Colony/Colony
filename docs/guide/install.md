# Installing Colony

New to Colony? The [tutorial](tutorial.md) walks through a first install.

## Arch Linux (AUR)

Two packages, pick one:

| Package | Install | Notes |
|---|---|---|
| `colony-bin` | `paru -S colony-bin` | The released binary, about 30 MB to download. Updated at every Colony release. |
| `colony-git` | `paru -S colony-git` | Built from the latest commit, about 5 minutes. Rebuilt on `paru -Syu` when the repository has moved. |

Both install `/usr/bin/colony` and a `colony.desktop` entry, so GNOME, KDE,
rofi and wofi find it.

## Direct binary download

Download the file for your platform from the
[latest release](https://github.com/Project-Colony/Colony/releases/latest):

| Platform | Asset |
|---|---|
| Linux (x86_64) | `colony-linux` |
| Windows (x86_64) | `colony-windows.exe` |
| macOS (Apple Silicon) | `colony-macos` |
| macOS (Intel) | `colony-macos-x86` |

```bash
chmod +x colony-linux && ./colony-linux
```

The Linux binary is built on Ubuntu 24.04 and needs glibc 2.39 or newer.

There is no installer. On macOS, Gatekeeper quarantines anything downloaded with
a browser, so clear the flag first: `xattr -d com.apple.quarantine colony-macos`.
To check a download yourself, see
[Verifying a signature by hand](../internals/release-signing.md#verifying-a-signature-by-hand).
A new version is published when its release is cut, not after every change, and
`/releases/latest` always points at the newest one.

## Build from source

```bash
git clone https://github.com/Project-Colony/Colony
cd Colony
cargo build --release
./target/release/colony
```

Requires Rust 1.100 or newer and a C compiler. No system libraries are needed:
on Linux, the D-Bus client Colony uses for the Secret Service is compiled from
source.

## Platforms

Colony is developed and tested on Linux. Windows and macOS builds are produced
by the same CI and they install and update apps, but they get
far less exercise, and some desktop integration is Linux-only.

| Platform | Architecture | Status | Notes |
|---|---|---|---|
| Linux | x86_64 | Supported | Primary platform. Menu entries for installed apps, `.desktop` scan of local apps. |
| Windows | x86_64 | Best-effort | Installs, updates and launches. No Start Menu shortcut is created for installed apps. |
| macOS | ARM (Apple Silicon) | Best-effort | Installs, updates and launches single-binary apps. `.app` bundles are not supported, and nothing is registered with Launch Services. |
| macOS | x86_64 (Intel) | Best-effort | As above. |

"Best-effort" means bug reports are welcome and will be fixed, but the platform
is not part of the routine test loop. If you use Colony on Windows or macOS and
something is wrong, please [open an issue](https://github.com/Project-Colony/Colony/issues):
that is how these move up.
