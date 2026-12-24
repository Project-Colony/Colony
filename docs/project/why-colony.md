# Why Colony exists, and where it stands

[Project Colony](https://github.com/Project-Colony) ships small desktop programs,
one GitHub repository and one set of release files each. Getting them by hand
means watching every repository, picking the right file for your platform,
checking its signature, and doing it all again at every update. Colony does that
for the whole organisation, next to the applications already on your system.

```
Project-Colony on GitHub             Colony                         your machine
  <app>/colony.json        -->  catalog, README, changelog
  <app> release files      -->  check .sig and signed .meta  -->  Colony/apps/<App>/  -->  launch
  Colony release           -->  self-update, never older     -->  colony (replaced in place)
```

## The catalog

There is nothing to register. Every public repository of the organisation with a
`colony.json` at its root appears in Colony, with its README, changelog and
licence, and can be installed once it has published a release for your platform.
You browse by category or search by name and description. Signing in with GitHub
is optional and only raises the API rate limit.

## Installing and updating

One click installs the build for your platform, one click updates it. Colony
verifies the release's ed25519 signature and its signed `.meta`, which binds the
file to its name, digest and version, and refuses a release older than the one
installed. An app that publishes no signature still installs, unless its
`colony.json` says it must be signed. Once an app has installed with a valid
signature, a later unsigned release of it is refused.

Colony compares each installed app, and itself, with its latest release. A badge
shows when a new version is out. An interrupted download resumes where it
stopped.

To update itself, Colony downloads its new version, verifies it, swaps itself in
and rolls back if the swap fails. An AUR install is updated with `paru -Syu`
instead.

## Launching

Colony apps and the applications already installed on your system are in the same
list: the `.desktop` entries on Linux, the Start Menu on Windows and the
`Applications` folders on macOS. On Linux, every app Colony installs also gets a
menu entry, so your desktop's own launcher finds it too.

## Preferences

Click **Colony** at the top of the sidebar for the [theme](../guide/themes.md)
and accent colour, text size, high contrast, a dyslexia-friendly font, reduced
motion, English or French, keyboard navigation, and the storage and update
settings.

## Status

Colony is developed and used on Linux, where it installs, updates and launches
the Project Colony apps. The Windows and macOS builds work but are best-effort
(see [Platforms](../guide/install.md#platforms)). CI builds and tests every
change on Linux, Windows and macOS, and checks that it still builds with Rust
1.100.

Self-update is fail-closed: it applies only a release whose ed25519 signature and
signed `.meta` check out, and never an older version than the one running.
v0.11.0 is the first release built, signed and published by the organisation's
shared sign-and-publish workflow, and the same run bumped the `colony-bin` AUR
package. Authenticode signing of the Windows build through SignPath is applied
for and not active yet.

Every Project Colony program's release downloads the latest `colony-linux`,
verifies its signatures and runs its `validate-manifest`, so a broken Colony
release blocks the releases of every other program.
