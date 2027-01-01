# Changelog

## [0.12.2](https://github.com/Project-Colony/Colony/compare/v0.12.1...v0.12.2) (2027-01-01)


### Fixes

* **deps:** bump zbus from 5.19.2 to 5.19.3 ([#140](https://github.com/Project-Colony/Colony/issues/140)) ([7fbe095](https://github.com/Project-Colony/Colony/commit/7fbe095b98a125c073e22418eabf0fdd21b19738))

## [0.12.1](https://github.com/Project-Colony/Colony/compare/v0.12.0...v0.12.1) (2026-12-31)


### Fixes

* **deps:** bump windows-registry from 0.6.1 to 0.101.0 ([#130](https://github.com/Project-Colony/Colony/issues/130)) ([fa4c0cc](https://github.com/Project-Colony/Colony/commit/fa4c0cc4a3074dc4d275da93efef6fbd7ac008c2))
* **deps:** bump windows-sys from 0.52.0 to 0.59.0 ([#129](https://github.com/Project-Colony/Colony/issues/129)) ([1ff36d0](https://github.com/Project-Colony/Colony/commit/1ff36d0762edf991cdf59af5c1cb54c05a5015f4))
* open the links inside an app's page ([#133](https://github.com/Project-Colony/Colony/issues/133)) ([7a8275a](https://github.com/Project-Colony/Colony/commit/7a8275a0cbe021e3c98fb043dbf599137ce9e04f))
* show the whole first sentence of an app's description ([#135](https://github.com/Project-Colony/Colony/issues/135)) ([b58846a](https://github.com/Project-Colony/Colony/commit/b58846a14dd2bfd4db85e975669dd1a32622a03a))

## [0.12.0](https://github.com/Project-Colony/Colony/compare/v0.11.5...v0.12.0) (2026-12-31)


### Features

* give Colony a new icon and logo ([#123](https://github.com/Project-Colony/Colony/issues/123)) ([a20fe82](https://github.com/Project-Colony/Colony/commit/a20fe822d4c8e2629b585a805c6419dc55805e1f))
* **ui:** draw discs instead of hexagons, and make summaries and tabs readable ([#126](https://github.com/Project-Colony/Colony/issues/126)) ([45ed049](https://github.com/Project-Colony/Colony/commit/45ed049388b3fc16927ca2e97470075cdc6b437c))


### Fixes

* **deps:** bump moxcms from 0.8.1 to 0.8.2 ([#128](https://github.com/Project-Colony/Colony/issues/128)) ([7832eca](https://github.com/Project-Colony/Colony/commit/7832eca5db591cb09af82834e34b7623c25e3343))
* **deps:** bump the cargo-minor group with 25 updates ([#127](https://github.com/Project-Colony/Colony/issues/127)) ([58ecaeb](https://github.com/Project-Colony/Colony/commit/58ecaeb8489a69e1abf172d57e0511781e122295))
* **deps:** update zbus and zvariant for three security advisories ([#132](https://github.com/Project-Colony/Colony/issues/132)) ([1199283](https://github.com/Project-Colony/Colony/commit/11992830abf7c2775d68894bd1d52ff623188833))


### Documentation

* shorten the README and move its long parts to docs/ ([#125](https://github.com/Project-Colony/Colony/issues/125)) ([57faa3a](https://github.com/Project-Colony/Colony/commit/57faa3a9fdf2e67590cb0abe1739703067eaa308))
* show Colony at a readable size in the README ([#131](https://github.com/Project-Colony/Colony/issues/131)) ([b3e09a4](https://github.com/Project-Colony/Colony/commit/b3e09a437bdd1b8be1f7925497494909377523ef))

## [0.11.5](https://github.com/Project-Colony/Colony/compare/v0.11.4...v0.11.5) (2026-12-18)


### Fixes

* **deps:** bump the cargo-minor group across 1 directory with 54 updates ([#121](https://github.com/Project-Colony/Colony/issues/121)) ([15f351a](https://github.com/Project-Colony/Colony/commit/15f351ad9d81a5f81b7c835a71188c5d96ce5f55))

## [0.11.4](https://github.com/Project-Colony/Colony/compare/v0.11.3...v0.11.4) (2026-11-24)


### Fixes

* **deps:** update dependencies and Rust to 1.100 and fix the open security advisories ([#113](https://github.com/Project-Colony/Colony/issues/113)) ([5cf5616](https://github.com/Project-Colony/Colony/commit/5cf5616f53c48aa44fd70e1ec715f5f324138aa8))

## [0.11.3](https://github.com/Project-Colony/Colony/compare/v0.11.2...v0.11.3) (2026-11-09)


### Fixes

* **release:** build the Linux binary on Ubuntu 24.04 so it runs on glibc 2.39 ([#108](https://github.com/Project-Colony/Colony/issues/108)) ([57a8db7](https://github.com/Project-Colony/Colony/commit/57a8db727f60fb6e6a9bdc1bc3ed3b10e666b60d))

## [0.11.2](https://github.com/Project-Colony/Colony/compare/v0.11.1...v0.11.2) (2026-11-09)


### Fixes

* **deps:** update dependencies and Rust to 1.99 and fix the open security advisories ([#106](https://github.com/Project-Colony/Colony/issues/106)) ([8e2dad6](https://github.com/Project-Colony/Colony/commit/8e2dad6899e372dfeff63d1323222b5709bae24d))

## [0.11.1](https://github.com/Project-Colony/Colony/compare/v0.11.0...v0.11.1) (2026-10-14)


### Fixes

* **ui:** draw every widget from the Colony palette and fonts and finish the French labels ([#97](https://github.com/Project-Colony/Colony/issues/97)) ([eae456f](https://github.com/Project-Colony/Colony/commit/eae456f8fc8638bc51aba98d4ce8a11919c09834))

## [0.11.0](https://github.com/Project-Colony/Colony/compare/v0.10.4...v0.11.0) (2026-10-12)


### Features

* rebuild Preferences, typography and sidebar navigation on the shared colony-ui kit ([#95](https://github.com/Project-Colony/Colony/issues/95)) ([e4876e6](https://github.com/Project-Colony/Colony/commit/e4876e6d8316ee207998e86bb8ac5305a608e70a))


### Fixes

* **paths:** recover the profile a skipped or failed migration left behind and prune update staging from the cache ([#88](https://github.com/Project-Colony/Colony/issues/88)) ([6fa151d](https://github.com/Project-Colony/Colony/commit/6fa151d2e7b1e61cb12705d93d192daf06b3532b))


### Internals

* store the GitHub token through keyring 4's native stores and sort the docs by reader ([#96](https://github.com/Project-Colony/Colony/issues/96)) ([60652fb](https://github.com/Project-Colony/Colony/commit/60652fbd1ba15960ea98c9ae634f1bcb6f0630bf))


### Documentation

* point app authors at the release template that signs outside the build ([#89](https://github.com/Project-Colony/Colony/issues/89)) ([13b39c2](https://github.com/Project-Colony/Colony/commit/13b39c2566528cadd413eb0149a8406096ec802e))

## [0.10.4](https://github.com/Project-Colony/Colony/compare/v0.10.3...v0.10.4) (2026-10-08)


### Bug Fixes

* **deps:** update rustls to 0.23.45 (RUSTSEC-2026-0285) ([#85](https://github.com/Project-Colony/Colony/issues/85)) ([4a8762a](https://github.com/Project-Colony/Colony/commit/4a8762aab1477878856de6073580567135cbd17d))

## [0.10.3](https://github.com/Project-Colony/Colony/compare/v0.10.2...v0.10.3) (2026-09-02)


### Bug Fixes

* **ui:** the selected settings category is now legible on the green accent too. 0.10.2 made it take its foreground from `contrast_on`, but colony-ui 0.1.4 still chose that foreground from a luminance threshold which mis-sorts green — 2.34:1 where the other end gives 7.45:1. colony-ui 0.1.5 compares both ends, so every accent improves. ([#80](https://github.com/Project-Colony/Colony/issues/80))
* **ui:** progress bars have a visible track on the Catppuccin themes. Their `bg_progress` was the same colour as the card behind it, so the track disappeared into it. ([#80](https://github.com/Project-Colony/Colony/issues/80))
* **ui:** the accent picker's check mark is legible on every accent. It was drawn in white, which falls below 3:1 on yellow, amber, green and orange. ([#80](https://github.com/Project-Colony/Colony/issues/80))


### Miscellaneous Chores

* release 0.10.3 ([#81](https://github.com/Project-Colony/Colony/issues/81)) ([19cebfa](https://github.com/Project-Colony/Colony/commit/19cebfa8106a7b818a76e183b5826f96fe8072cc))

## [0.10.2](https://github.com/Project-Colony/Colony/compare/v0.10.1...v0.10.2) (2026-09-02)


### Bug Fixes

* **ui:** make the selected settings category legible ([#78](https://github.com/Project-Colony/Colony/issues/78)) ([ba70cc0](https://github.com/Project-Colony/Colony/commit/ba70cc0f7b77b60ea95a2874360a5f1545952c77))

## [0.10.1](https://github.com/Project-Colony/Colony/compare/v0.10.0...v0.10.1) (2026-08-27)


### Bug Fixes

* **release:** give gh the repo, and make a tagged release recoverable ([#71](https://github.com/Project-Colony/Colony/issues/71)) ([836f2e2](https://github.com/Project-Colony/Colony/commit/836f2e2e4884c846d287a956badfb4d82ec0597d))
* **release:** let a recovery dispatch actually reach the build ([#73](https://github.com/Project-Colony/Colony/issues/73)) ([5e6b9ba](https://github.com/Project-Colony/Colony/commit/5e6b9ba62fb853012efe5d495b0d313bd5b2a550))
* **release:** suppress the implicit success() that kept skipping the build ([#74](https://github.com/Project-Colony/Colony/issues/74)) ([919500c](https://github.com/Project-Colony/Colony/commit/919500cfe93e35da2f1ea7714f57d20d59f5acb5))
* **release:** upload with gh, not an action that insists on managing the draft ([#75](https://github.com/Project-Colony/Colony/issues/75)) ([d93b770](https://github.com/Project-Colony/Colony/commit/d93b77096d2122cbaeece64eceeacf0d8950c2d5))

## [0.10.0](https://github.com/Project-Colony/Colony/compare/v0.9.2...v0.10.0) (2026-08-27)


### Features

* close the audit backlog - honest update checks, resumable installs, and a trust chain that reaches the apps ([#68](https://github.com/Project-Colony/Colony/issues/68)) ([89028f7](https://github.com/Project-Colony/Colony/commit/89028f7ff961c735a717086c5caa23b6ca6b872b))


### Bug Fixes

* **release:** keep the release a draft - the uploader was publishing it ([#70](https://github.com/Project-Colony/Colony/issues/70)) ([54305c4](https://github.com/Project-Colony/Colony/commit/54305c450fb989c37aaa5732dde6f63ab7372faf))

## [0.9.2](https://github.com/Project-Colony/Colony/compare/v0.9.1...v0.9.2) (2026-08-01)


### Bug Fixes

* **ci:** stop leaving stale versions behind in the AUR .SRCINFO ([#62](https://github.com/Project-Colony/Colony/issues/62)) ([798c1dd](https://github.com/Project-Colony/Colony/commit/798c1dd5661187e70949f64691c886ba4c56b2e2))

## [0.9.1](https://github.com/Project-Colony/Colony/compare/v0.9.0...v0.9.1) (2026-07-25)


### Bug Fixes

* **security:** close audit findings on install paths, URI opening and update trust ([fdc9e16](https://github.com/Project-Colony/Colony/commit/fdc9e16163e4c7b7914b8173c28ae4ea4758edbe))

## [0.9.0](https://github.com/Project-Colony/Colony/compare/v0.8.0...v0.9.0) (2026-07-20)


### Features

* signature enforcement, strict ed25519, and self-update TOCTOU fix ([#50](https://github.com/Project-Colony/Colony/issues/50)) ([1f57b45](https://github.com/Project-Colony/Colony/commit/1f57b456ddd39a5b906a70ff1b5a7a0c02cdfb9b))
* UX polish batch and github.rs facade removal ([#53](https://github.com/Project-Colony/Colony/issues/53)) ([a10f33a](https://github.com/Project-Colony/Colony/commit/a10f33add55a4b0dc2843293de5fd34d5a3d24f9))


### Bug Fixes

* **ci:** AUR bump compatible with the two-source PKGBUILD (binary + icon) ([#51](https://github.com/Project-Colony/Colony/issues/51)) ([a3a981a](https://github.com/Project-Colony/Colony/commit/a3a981a284e81ff8a2eaeb795106944c5ec99b15))

## [0.8.0](https://github.com/Project-Colony/Colony/compare/v0.7.1...v0.8.0) (2026-07-20)


### Features

* Colony's own app icon in the blessed assets/icons/ layout ([#49](https://github.com/Project-Colony/Colony/issues/49)) ([ab30ded](https://github.com/Project-Colony/Colony/commit/ab30dedcf915d43b75f1ab5b2f6ada827c181485))
* download size and speed in the progress toast; keyboard grid navigation ([#47](https://github.com/Project-Colony/Colony/issues/47)) ([f2e7d8f](https://github.com/Project-Colony/Colony/commit/f2e7d8f154a98a3066d7dc82c3d86a2b961b279b))
* live language switching and desktop entries for installed apps ([#46](https://github.com/Project-Colony/Colony/issues/46)) ([2931f36](https://github.com/Project-Colony/Colony/commit/2931f36dd3985fe96d23ec7d327e6740967bc723))
* local-app cards with explicit controls, local favorites, persisted window size ([#37](https://github.com/Project-Colony/Colony/issues/37)) ([d6b15c9](https://github.com/Project-Colony/Colony/commit/d6b15c90a3e2def1a0dbd71991968a3df3314b20))
* one-click Update All and per-release 'What's new' notes ([#35](https://github.com/Project-Colony/Colony/issues/35)) ([f6f6fa0](https://github.com/Project-Colony/Colony/commit/f6f6fa04fbe815f4724eb48cb6d9412a1e93ce98))
* store hygiene - orphan cache pruning, description search, installed version ([#36](https://github.com/Project-Colony/Colony/issues/36)) ([3de8cd5](https://github.com/Project-Colony/Colony/commit/3de8cd5ca7d242a365ba01c54ab8afb8af4b13a6))
* verify app release signatures and expressive filePattern globs ([#42](https://github.com/Project-Colony/Colony/issues/42)) ([31f60cd](https://github.com/Project-Colony/Colony/commit/31f60cd041248c60057d5839db8223705b81b4fa))


### Bug Fixes

* eight small verified defects from the audit's long tail ([#39](https://github.com/Project-Colony/Colony/issues/39)) ([dd7f6b8](https://github.com/Project-Colony/Colony/commit/dd7f6b8b3c8080cf7a9328ed262d96d73db5a62a))
* make installs atomic with their metadata; safer asset matching and launch paths ([#32](https://github.com/Project-Colony/Colony/issues/32)) ([d4159b1](https://github.com/Project-Colony/Colony/commit/d4159b1c4cd14c69fc93fb9261cb7283c41b4bcb))
* state-integrity pass on the update loop (detail by name, honest checks, badge lifecycle) ([#30](https://github.com/Project-Colony/Colony/issues/30)) ([e5870da](https://github.com/Project-Colony/Colony/commit/e5870da41723cbeaf668c63ab40b7a35d3462fc6))
* typed 404 classification and package-manager guidance for self-update ([#33](https://github.com/Project-Colony/Colony/issues/33)) ([315bc4d](https://github.com/Project-Colony/Colony/commit/315bc4d9b4b089ce077a9b9abe2d978f858c11a0))


### Performance Improvements

* cache per-repo install status instead of per-frame disk I/O ([#48](https://github.com/Project-Colony/Colony/issues/48)) ([d6583a5](https://github.com/Project-Colony/Colony/commit/d6583a5bd12fe91b40fd29fc60848708cec127e3))

## [0.7.1](https://github.com/Project-Colony/Colony/compare/v0.7.0...v0.7.1) (2026-07-20)


### Bug Fixes

* browse and install from the catalog without GitHub sign-in ([#28](https://github.com/Project-Colony/Colony/issues/28)) ([8d9f691](https://github.com/Project-Colony/Colony/commit/8d9f691b62d789375360c41fe952a978f93575e6))
* **ci:** sign release assets in CI and chain the AUR bump after the build ([#27](https://github.com/Project-Colony/Colony/issues/27)) ([fa803e2](https://github.com/Project-Colony/Colony/commit/fa803e2de1293b21ecb43faa0f7d313623fa4bdd))

## [0.7.0](https://github.com/Project-Colony/Colony/compare/v0.6.0...v0.7.0) (2026-07-16)


### Features

* **themes:** Stellar Blade character theme family (5 palettes) ([9b102ee](https://github.com/Project-Colony/Colony/commit/9b102ee0026a753e79a81cbd1146428837033f87))

## [0.6.0](https://github.com/Project-Colony/Colony/compare/v0.5.0...v0.6.0) (2026-07-13)


### Features

* per-app icons in the grid (decentralized, PNG) ([#23](https://github.com/Project-Colony/Colony/issues/23)) ([4b45ed8](https://github.com/Project-Colony/Colony/commit/4b45ed8807a8891ae04e165b0918aeb67bb207a4))

## [0.5.0](https://github.com/Project-Colony/Colony/compare/v0.4.2...v0.5.0) (2026-07-08)


### Features

* signed self-update, Hive app grid, and audit hardening ([#20](https://github.com/Project-Colony/Colony/issues/20)) ([849828e](https://github.com/Project-Colony/Colony/commit/849828ed2ff643114e98d45c418f36159866e373))

## [0.4.2](https://github.com/Project-Colony/Colony/compare/v0.4.1...v0.4.2) (2026-06-02)


### Bug Fixes

* **config:** resolve config from user/exe dirs and embed shipped categories ([#18](https://github.com/Project-Colony/Colony/issues/18)) ([a203d5e](https://github.com/Project-Colony/Colony/commit/a203d5e4abbe47cc7ee25c53fd6006c3af52c1b5))

## [0.4.1](https://github.com/Project-Colony/Colony/compare/v0.4.0...v0.4.1) (2026-06-02)


### Bug Fixes

* **deps:** bump openssl, rustls-webpki, tar to clear 15 Dependabot alerts ([#16](https://github.com/Project-Colony/Colony/issues/16)) ([1d9c789](https://github.com/Project-Colony/Colony/commit/1d9c78933ece111bdcf203050c8c4285e1812556))

## [0.4.0](https://github.com/Project-Colony/Colony/compare/v0.3.0...v0.4.0) (2026-04-20)


### Features

* **tutorial:** spotlight real UI zones on first launch ([#14](https://github.com/Project-Colony/Colony/issues/14)) ([90bbc5f](https://github.com/Project-Colony/Colony/commit/90bbc5f1b488dc77270b53364508e25cc5b356f5))

## [0.3.0](https://github.com/Project-Colony/Colony/compare/v0.2.1...v0.3.0) (2026-04-19)


### Features

* **ui:** shields.io badges as pills + native table rendering ([#12](https://github.com/Project-Colony/Colony/issues/12)) ([a90ac70](https://github.com/Project-Colony/Colony/commit/a90ac70eec7c60134c28fc9cd3f65c189947a92e))

## [0.2.1](https://github.com/Project-Colony/Colony/compare/v0.2.0...v0.2.1) (2026-04-19)


### Bug Fixes

* **ui:** embed FontAwesome 6 Free for properly centered icons ([#9](https://github.com/Project-Colony/Colony/issues/9)) ([8583e2f](https://github.com/Project-Colony/Colony/commit/8583e2f7715369182cf474e88a3d563442facd43))

## [0.2.0](https://github.com/Project-Colony/Colony/compare/v0.1.4...v0.2.0) (2026-04-18)


### Features

* **onboarding:** carousel 3 étapes pour le premier lancement ([08c6019](https://github.com/Project-Colony/Colony/commit/08c60191388255c06797168b1017ac4f85bc8bf9))


### Bug Fixes

* **ui:** dismiss GitHub/Settings overlays when a sidebar section is clicked ([6021bdf](https://github.com/Project-Colony/Colony/commit/6021bdfde3bb1a50da4aed2fb3256d47700cac5a))

## [0.1.4](https://github.com/Project-Colony/Colony/compare/v0.1.3...v0.1.4) (2026-03-08)


### Bug Fixes

* hide console window on Windows ([5935427](https://github.com/Project-Colony/Colony/commit/5935427fdfe59df1950b23d3fbbd009c01cefa7c))

## [0.1.3](https://github.com/Project-Colony/Colony/compare/v0.1.2...v0.1.3) (2026-03-08)


### Bug Fixes

* handle raw binaries in extract_binary_from_archive ([fb6c526](https://github.com/Project-Colony/Colony/commit/fb6c526e493fe1d430389423580146bc55faa88e))

## [0.1.2](https://github.com/Project-Colony/Colony/compare/v0.1.1...v0.1.2) (2026-03-08)


### Bug Fixes

* security hardening and i18n cleanup ([50b5e65](https://github.com/Project-Colony/Colony/commit/50b5e65a0b0c4d22eea74678e75697039cc88467))

## [0.1.1](https://github.com/Project-Colony/Colony/compare/v0.1.0...v0.1.1) (2026-03-02)


### Bug Fixes

* resolve clippy warnings (unnecessary unwrap, type complexity, redundant closure) ([17382b5](https://github.com/Project-Colony/Colony/commit/17382b5d7f40240d0ba1217af15f2ed2332b5b29))

## 0.1.0 (2026-03-02)


### Features

* Colony launcher — browse, install, update, and launch Colony apps ([20cc20d](https://github.com/Project-Colony/Colony/commit/20cc20d6e60605d4f10bb80b69c1fcd3619d7978))
