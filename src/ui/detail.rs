use colony_ui::{fonts, sz, ui_font, ui_font_bold, ui_font_medium};
use iced::widget::{button, column, container, markdown, rich_text, row, scrollable, text, Row};
use iced::{Element, Fill, Length};

use crate::github::{self, ColonyRepo};
use crate::message::Message;
use crate::state::{capitalize_platform, App, DetailTab};
use crate::ui::glyph_label;
use crate::ui::theme::{self, Palette};

/// Custom markdown viewer: same defaults as iced, minus the internal
/// horizontal `scrollable` that iced wraps around code blocks. That inner
/// scrollable captures mouse-wheel events even for vertical scroll, blocking
/// the parent scrollable that wraps the whole detail view.
///
/// Tables keep iced's default rendering (the same scroll-capture quirk
/// applies over tables, but those are a smaller hover target than code blocks
/// in typical READMEs).
struct ColonyMdViewer;

impl<'a> markdown::Viewer<'a, Message> for ColonyMdViewer {
    fn on_link_click(url: markdown::Uri) -> Message {
        Message::OpenUrl(url.to_string())
    }

    fn code_block(
        &self,
        settings: markdown::Settings,
        _language: Option<&'a str>,
        _code: &'a str,
        lines: &'a [markdown::Text],
    ) -> Element<'a, Message> {
        container(
            container(column(lines.iter().map(|line| {
                rich_text(line.spans(settings.style))
                    .on_link_click(Self::on_link_click)
                    .font(settings.style.code_block_font)
                    .size(settings.code_size)
                    .into()
            })))
            .padding(settings.code_size),
        )
        .width(Length::Fill)
        .padding(settings.code_size / 4)
        .style(|_theme| container::Style {
            background: Some(Palette::BG_CARD().into()),
            text_color: Some(Palette::TEXT_PRIMARY()),
            border: iced::Border {
                color: Palette::BORDER_SUBTLE(),
                width: 1.0,
                radius: 6.0.into(),
            },
            ..Default::default()
        })
        .into()
    }
}

/// Markdown styling from the Colony palette and fonts. iced's
/// `Style::from_palette` sets white inline code on near-black and the system
/// monospace font whatever the theme, and its body font is the default font
/// captured at startup, so READMEs ignored the dyslexia font until a restart.
/// JetBrains Mono is already monospace, so code needs no fourth font.
fn md_style() -> markdown::Style {
    let font = ui_font();
    markdown::Style {
        font,
        inline_code_highlight: markdown::Highlight {
            background: Palette::BG_CARD().into(),
            border: iced::border::rounded(4),
        },
        inline_code_padding: iced::padding::left(1).right(1),
        inline_code_color: Palette::TEXT_PRIMARY(),
        inline_code_font: font,
        code_block_font: font,
        link_color: Palette::ACCENT(),
    }
}

impl App {
    pub(crate) fn view_colony_detail<'a>(&'a self, repo: &'a ColonyRepo) -> Element<'a, Message> {
        let back_button = button(text(crate::i18n::t("back")).size(sz(13)).font(ui_font()))
            .on_press(Message::ColonyRepoBack)
            .padding([8, 16])
            .style(|_theme, status| {
                crate::ui::theme::action_button_style(
                    status,
                    Palette::BTN_DEFAULT(),
                    Palette::BTN_HOVER(),
                    Palette::BTN_PRESSED(),
                )
            });

        let title = text(repo.display_name())
            .size(sz(24))
            .font(ui_font_bold())
            .color(Palette::TEXT_PRIMARY());

        // Tab bar
        let tabs: Vec<(DetailTab, String)> = vec![
            (DetailTab::ReadMe, crate::i18n::t("tab_readme")),
            (DetailTab::License, crate::i18n::t("tab_license")),
            (DetailTab::Changelog, crate::i18n::t("tab_changelog")),
        ];
        let mut tab_buttons: Vec<Element<'_, Message>> = Vec::new();
        for (tab_val, label) in tabs {
            let is_selected = self.detail_tab == tab_val;
            tab_buttons.push(
                button(text(label).size(sz(13)).font(ui_font()))
                    .on_press(Message::DetailTabSelected(tab_val))
                    .padding([6, 14])
                    .style(move |_theme, status| {
                        let bg = match status {
                            _ if is_selected => Palette::ACCENT(),
                            button::Status::Hovered => Palette::BG_CARD_HOVER(),
                            _ => iced::Color::TRANSPARENT,
                        };
                        button::Style {
                            background: Some(bg.into()),
                            // In some themes the text and the accent are one colour.
                            text_color: if is_selected {
                                theme::contrast_on(Palette::ACCENT())
                            } else {
                                Palette::TEXT_MUTED()
                            },
                            border: iced::Border::default().rounded(6),
                            ..Default::default()
                        }
                    })
                    .into(),
            );
        }
        let tab_bar = Row::with_children(tab_buttons)
            .spacing(4)
            .align_y(iced::Alignment::Center);

        // Whether this tab has no document is precomputed alongside the parsed
        // Markdown cache (refresh_detail_markdown), so the view performs no
        // per-frame disk reads.
        let is_placeholder = self.detail_is_placeholder;

        // Parsed Markdown comes from self.detail_blocks, kept up-to-date by the
        // update-side helper. Placeholder text falls back to plain muted text.
        let md_settings = markdown::Settings::with_text_size(sz(14), md_style());
        let description: Element<'_, Message> = if is_placeholder {
            text(crate::i18n::t("tab_not_available"))
                .size(sz(14))
                .font(ui_font())
                .color(Palette::TEXT_MUTED())
                .into()
        } else {
            crate::ui::markdown_blocks::view(&self.detail_blocks, md_settings, &ColonyMdViewer)
        };

        let language = text(crate::i18n::t_fmt(
            "language_label",
            &[("lang", &repo.language)],
        ))
        .size(sz(12))
        .font(ui_font())
        .color(Palette::TEXT_MUTED());

        // Favorite button - FontAwesome 6 Free, solid/regular variant for filled/empty.
        // Same codepoint \u{f005} in both variants; the weight picks the glyph.
        let is_fav = self.is_favorite(&repo.name);
        let fav_color = if is_fav {
            Palette::WARNING()
        } else {
            Palette::TEXT_DIM()
        };
        let fav_font = if is_fav {
            fonts::icon_font()
        } else {
            fonts::icon_font_regular()
        };
        let fav_btn = button(
            text("\u{f005}")
                .size(sz(18))
                .font(fav_font)
                .color(fav_color),
        )
        .on_press(Message::ToggleFavorite(repo.name.clone()))
        .padding([8, 12])
        .style(move |_theme, status| {
            let bg = match status {
                button::Status::Hovered => Palette::BG_CARD_HOVER(),
                _ => iced::Color::TRANSPARENT,
            };
            button::Style {
                background: Some(bg.into()),
                text_color: Palette::TEXT_PRIMARY(),
                border: iced::Border::default().rounded(8),
                ..Default::default()
            }
        });

        // Platform tags
        let platform_labels: Vec<Element<'_, Message>> = repo
            .manifest
            .platforms
            .iter()
            .map(|p| {
                text(capitalize_platform(p))
                    .size(sz(12))
                    .font(ui_font())
                    .color(Palette::TEXT_DIM())
                    .into()
            })
            .collect();

        let mut footer_items: Vec<Element<'_, Message>> = Vec::new();
        // Store-basics metadata: the installed version was recorded at install
        // time but never shown anywhere on the detail page.
        if let Some(installed) = self
            .install_status
            .get(&repo.name)
            .and_then(|(_, v)| v.clone())
        {
            footer_items.push(
                text(crate::i18n::t_fmt(
                    "installed_version",
                    &[("version", &installed)],
                ))
                .size(sz(12))
                .font(ui_font())
                .color(Palette::TEXT_DIM())
                .into(),
            );
        }
        // What the store is OFFERING, next to what is installed: the three
        // questions every app store answers on the product page and Colony
        // could not. The tag comes from the manifest for free; size and date
        // arrive with the release-notes fetch, so they appear once the user has
        // asked for the notes rather than costing a request per card.
        if let Some(entry) = repo
            .manifest
            .release_files
            .get(github::current_platform_key())
        {
            let facts = self.release_facts.get(&repo.name);
            let offered_tag = facts
                .map(|f| f.tag.as_str())
                .filter(|t| !t.is_empty())
                .unwrap_or(entry.tag.as_str());
            if !offered_tag.eq_ignore_ascii_case("latest") {
                footer_items.push(
                    text(crate::i18n::t_fmt(
                        "offered_version",
                        &[("version", offered_tag)],
                    ))
                    .size(sz(12))
                    .font(ui_font())
                    .color(Palette::TEXT_DIM())
                    .into(),
                );
            }
            if let Some(size) = facts.and_then(|f| f.size) {
                footer_items.push(
                    text(crate::state::human_bytes(size))
                        .size(sz(12))
                        .font(ui_font())
                        .color(Palette::TEXT_DIM())
                        .into(),
                );
            }
            if let Some(date) = facts.and_then(|f| f.published_at.as_deref()) {
                // ISO-8601 from the API; the date half is what a user reads.
                let day = date.split('T').next().unwrap_or(date);
                footer_items.push(
                    text(day.to_string())
                        .size(sz(12))
                        .font(ui_font())
                        .color(Palette::TEXT_DIM())
                        .into(),
                );
            }
        }
        footer_items.push(container(text("")).width(Fill).into());
        for pt in platform_labels {
            footer_items.push(pt);
        }
        footer_items.push(language.into());

        let footer = Row::with_children(footer_items)
            .spacing(16)
            .align_y(iced::Alignment::End);

        // Action row: Launch if installed, Download if not
        let installed_path = crate::persistence::installed_app_path(repo);
        let current_platform = github::current_platform_key();

        let action_row = if let Some(app_path) = installed_path {
            // App is installed - show Launch + Update buttons, and uninstall trash button
            let launch_label = crate::i18n::t_fmt("launch", &[("name", &repo.manifest.name)]);
            let launch_btn = button(glyph_label("\u{f04b}", launch_label, 14, ui_font_medium()))
                .on_press_maybe(if self.is_downloading {
                    None
                } else {
                    Some(Message::LaunchColonyApp(app_path))
                })
                .padding([12, 24])
                .style(move |_theme, status| {
                    crate::ui::theme::action_button_style(
                        status,
                        Palette::BTN_SUCCESS(),
                        Palette::BTN_SUCCESS_HOVER(),
                        Palette::BTN_SUCCESS_PRESSED(),
                    )
                });

            let repo_name = repo.name.clone();
            let platform_key = current_platform.to_string();
            let update_btn = button(glyph_label(
                "\u{f021}",
                crate::i18n::t("update"),
                13,
                ui_font(),
            ))
            .on_press_maybe(if self.is_downloading {
                None
            } else {
                Some(Message::DownloadRelease(repo_name, platform_key))
            })
            .padding([10, 20])
            .style(move |_theme, status| {
                crate::ui::theme::action_button_style(
                    status,
                    Palette::BTN_DEFAULT(),
                    Palette::BTN_HOVER(),
                    Palette::BTN_PRESSED(),
                )
            });

            // Uninstall now triggers confirmation dialog
            let uninstall_repo_name = repo.name.clone();
            let uninstall_btn = button(
                text("\u{f1f8}")
                    .size(sz(14))
                    .font(fonts::glyph_font())
                    .center(),
            )
            // The only action here that was not gated on a running download.
            // Uninstalling mid-install remove_dir_all's the directory the
            // detached blocking install is still renaming into, and the install
            // then fails with a bare ENOENT.
            .on_press_maybe(
                (!self.is_downloading).then_some(Message::ConfirmUninstall(uninstall_repo_name)),
            )
            .padding(iced::Padding {
                top: 10.0,
                right: 14.0,
                bottom: 10.0,
                left: 12.0,
            })
            .style(move |_theme, status| {
                crate::ui::theme::action_button_style(
                    status,
                    Palette::BTN_DEFAULT(),
                    Palette::BTN_TRASH_HOVER(),
                    Palette::BTN_TRASH_PRESSED(),
                )
            });

            let spacer: Element<'_, Message> = container(text("")).width(Fill).into();
            Row::new()
                .push(uninstall_btn)
                .push(spacer)
                .push(launch_btn)
                .push(update_btn)
                .spacing(12)
                .align_y(iced::Alignment::Center)
        } else {
            // Not installed - single download button for current platform
            let spacer: Element<'_, Message> = container(text("")).width(Fill).into();
            if repo.manifest.release_files.contains_key(current_platform) {
                let repo_name = repo.name.clone();
                let platform_key = current_platform.to_string();
                let is_dl = self.is_downloading;
                let dl_btn = button(glyph_label(
                    "\u{f019}",
                    crate::i18n::t("download"),
                    14,
                    ui_font_medium(),
                ))
                .on_press_maybe(if is_dl {
                    None
                } else {
                    Some(Message::DownloadRelease(repo_name, platform_key))
                })
                .padding([12, 24])
                .style(move |_theme, status| {
                    crate::ui::theme::action_button_style(
                        status,
                        Palette::BTN_DEFAULT(),
                        Palette::BTN_HOVER(),
                        Palette::BTN_PRESSED(),
                    )
                });
                Row::new()
                    .push(spacer)
                    .push(dl_btn)
                    .spacing(12)
                    .align_y(iced::Alignment::Center)
            } else {
                // Two very different situations wore the same label. A manifest
                // that declares platforms, none of them yours, genuinely has no
                // build for you. A manifest that declares NONE at all means
                // Colony could not match the repo's release assets to any
                // convention - which is the app author's problem, not the
                // user's, and reads as "Colony is broken" when it says only
                // "not available for your platform". (Eidos is the live case:
                // its assets are named eidos-1.12.0-x86_64-linux.tar.gz.)
                let key = if repo.manifest.release_files.is_empty() {
                    "no_release_unrecognized"
                } else {
                    "no_release_platform"
                };
                let no_release = text(crate::i18n::t(key))
                    .size(sz(12))
                    .font(ui_font())
                    .color(Palette::TEXT_MUTED());
                let spacer2: Element<'_, Message> = container(text("")).width(Fill).into();
                Row::new().push(spacer2).push(no_release)
            }
        };

        // "View on GitHub": html_url is fetched with the catalog but was never
        // surfaced anywhere in the UI.
        let github_url = repo.html_url.clone();
        let github_btn = button(glyph_label(
            "\u{f09b}",
            crate::i18n::t("view_on_github"),
            13,
            ui_font(),
        ))
        .on_press(Message::OpenUrl(github_url))
        .padding([8, 12])
        .style(|_theme, status| {
            let bg = match status {
                button::Status::Hovered => Palette::BG_CARD_HOVER(),
                _ => iced::Color::TRANSPARENT,
            };
            button::Style {
                background: Some(bg.into()),
                text_color: Palette::TEXT_MUTED(),
                border: iced::Border::default().rounded(8),
                ..Default::default()
            }
        });

        let header = row![
            back_button,
            container(text("")).width(Fill),
            github_btn,
            fav_btn
        ]
        .width(Fill)
        .spacing(4)
        .align_y(iced::Alignment::Center);

        // Wrap markdown in a Shrink-sized container so the outer scrollable
        // sees the true content height (iced #2630 - markdown rich_text can
        // otherwise hide overflow from the parent).
        let desc_container = container(description)
            .width(Length::Shrink)
            .height(Length::Shrink)
            .padding([16, 24]);

        let body = scrollable(desc_container).width(Fill).height(Fill);

        // "What's new" panel when an update is pending: the GitHub release
        // body, fetched on demand and rendered from pre-parsed blocks (zero
        // per-frame markdown parsing).
        //
        // Gated on a PENDING UPDATE, this whole panel was unreachable for an app
        // the user was evaluating, or for the version they already run - and
        // `fetch_release_notes` already had a fallback to the manifest's pinned
        // tag that nothing could ever call. The Changelog tab is not a
        // substitute: it reads a cached CHANGELOG.md that many repos do not
        // have. Now it renders for any repo that ships a release here, titled
        // with the pending tag when there is one and the pinned tag otherwise.
        let notes_tag: Option<String> =
            self.available_updates.get(&repo.name).cloned().or_else(|| {
                repo.manifest
                    .release_files
                    .get(current_platform)
                    .map(|entry| entry.tag.clone())
            });
        let whats_new: Element<'_, Message> = if let Some(ref new_tag) = notes_tag {
            {
                match self.release_notes.get(&repo.name) {
                    Some((tag, blocks)) if tag == new_tag => {
                        let md_settings = markdown::Settings::with_text_size(sz(13), md_style());
                        let notes_title =
                            text(crate::i18n::t_fmt("whats_new", &[("version", new_tag)]))
                                .size(sz(14))
                                .font(ui_font_medium())
                                .color(Palette::ACCENT());
                        let notes_body: Element<'_, Message> = if blocks.is_empty() {
                            text(crate::i18n::t("tab_not_available"))
                                .size(sz(13))
                                .font(ui_font())
                                .color(Palette::TEXT_MUTED())
                                .into()
                        } else {
                            crate::ui::markdown_blocks::view(blocks, md_settings, &ColonyMdViewer)
                        };
                        container(column![notes_title, notes_body].spacing(8))
                            .padding(14)
                            .width(Fill)
                            .style(|_theme| container::Style {
                                background: Some(Palette::BG_CARD().into()),
                                border: iced::Border::default().rounded(10),
                                ..Default::default()
                            })
                            .into()
                    }
                    _ => {
                        let fetching = self.fetching_notes.contains(&repo.name);
                        let glyph = if fetching { "\u{f110}" } else { "\u{f05a}" };
                        let label = crate::i18n::t_fmt("whats_new", &[("version", new_tag)]);
                        let btn = button(glyph_label(glyph, label, 13, ui_font()))
                            .padding([8, 14])
                            .style(|_theme, status| {
                                let bg = match status {
                                    button::Status::Hovered => Palette::BG_CARD_HOVER(),
                                    _ => Palette::BG_SELECTED(),
                                };
                                button::Style {
                                    background: Some(bg.into()),
                                    text_color: Palette::ACCENT(),
                                    border: iced::Border::default().rounded(6),
                                    ..Default::default()
                                }
                            });
                        let btn = if fetching {
                            btn
                        } else {
                            btn.on_press(Message::FetchReleaseNotes(repo.name.clone()))
                        };
                        container(btn).width(Fill).into()
                    }
                }
            }
        } else {
            container(text("")).into()
        };

        let detail = column![
            header,
            container(title).width(Fill).center_x(Fill),
            container(text("")).height(8),
            container(tab_bar).width(Fill).center_x(Fill),
            container(text("")).height(4),
            whats_new,
            body,
            container(action_row).width(Fill),
            container(text("")).height(8),
            footer
        ]
        .spacing(8)
        .padding(24)
        .width(Fill)
        .height(Fill);

        container(detail)
            .style(|_theme| container::Style {
                background: Some(Palette::BG_PRIMARY().into()),
                ..Default::default()
            })
            .width(Fill)
            .height(Fill)
            .into()
    }
}
