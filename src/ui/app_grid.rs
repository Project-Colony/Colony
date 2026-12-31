use colony_ui::{fonts, sz, ui_font, ui_font_medium};
use iced::widget::{button, column, container, row, scrollable, text, text_input, Column, Row};
use iced::{Color, Element, Fill, Length};

use crate::github::ColonyRepo;
use crate::message::Message;
use crate::scan::{AppCategory, Application};
use crate::state::App;
use crate::ui::glyph_label;
use crate::ui::theme::{self, Palette};

/// Filled circle from the embedded Nerd Font: the dot in front of a status.
const DOT: &str = "\u{f111}";

/// One-line card summary from a README: its first sentence of prose. Headings,
/// badge rows and the HTML that centres a header are skipped, the lines a
/// paragraph is wrapped into are joined, and light inline Markdown is dropped so
/// the card shows plain text, not `**bold**` / `[text](url)`.
fn card_summary(desc: &str) -> String {
    let is_prose = |l: &&str| {
        !l.is_empty()
            && !l.starts_with('#')
            && !l.starts_with('<')
            && !l.starts_with("![")
            && !l.starts_with("[![")
    };
    let paragraph: Vec<&str> = desc
        .lines()
        .map(str::trim)
        .skip_while(|l| !is_prose(l))
        .take_while(is_prose)
        .collect();
    first_sentence(&strip_inline_markdown(&paragraph.join(" "))).to_string()
}

/// `text` up to its first full stop, exclamation or question mark that ends a
/// sentence: the next word starts with a capital, so "e.g. this" goes on.
fn first_sentence(text: &str) -> &str {
    for (i, mark) in text.match_indices(['.', '!', '?']) {
        let end = i + mark.len();
        let next = text[end..].strip_prefix(' ').and_then(|t| t.chars().next());
        if next.is_some_and(char::is_uppercase) {
            return &text[..end];
        }
    }
    text
}

/// Drop `*` / `_` emphasis and `` ` `` code marks, and reduce `[text](url)` (and
/// `![alt](url)`) to just the text.
fn strip_inline_markdown(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '*' | '`' | '_' => i += 1,
            '!' if chars.get(i + 1) == Some(&'[') => i += 1, // image marker
            '[' => {
                if let Some(close) = chars[i..].iter().position(|&c| c == ']') {
                    out.extend(chars[i + 1..i + close].iter());
                    i += close + 1;
                    if chars.get(i) == Some(&'(') {
                        if let Some(p) = chars[i..].iter().position(|&c| c == ')') {
                            i += p + 1;
                        } else {
                            i += 1;
                        }
                    }
                } else {
                    out.push('[');
                    i += 1;
                }
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    out.trim().to_string()
}

/// Arrange card elements into a grid of `cols` columns, padding the final row
/// with empty cells so cards keep a consistent width.
fn build_card_grid<'a>(cards: Vec<Element<'a, Message>>, cols: usize) -> Column<'a, Message> {
    let cols = cols.max(1);
    let mut rows: Vec<Element<'a, Message>> = Vec::new();
    let mut current: Vec<Element<'a, Message>> = Vec::new();
    for card in cards {
        current.push(card);
        if current.len() == cols {
            rows.push(
                Row::with_children(std::mem::take(&mut current))
                    .spacing(12)
                    .into(),
            );
        }
    }
    if !current.is_empty() {
        while current.len() < cols {
            current.push(container(column![]).width(Fill).into());
        }
        rows.push(Row::with_children(current).spacing(12).into());
    }
    Column::with_children(rows).spacing(12)
}

impl App {
    /// Horizontal cards render as a single-column list: full-width rows
    /// keep the icon / name / status on one clean vertical rail, and a small
    /// curated catalog reads better as a list than a sparse grid.
    fn grid_columns(_width: f32) -> usize {
        1
    }

    /// The tile of an app without an icon: a disc in the app's stable tint, with
    /// the category glyph in its centre.
    fn disc_tile<'a>(&self, tint: Color, glyph: &'static str) -> Element<'a, Message> {
        // Font Awesome, not the Nerd Font: there a glyph is wider than its
        // advance, and would sit to the right of the centre.
        let glyph = text(glyph)
            .size(sz(18))
            .font(fonts::icon_font())
            .color(theme::contrast_on(tint));
        let disc = container(glyph)
            .center(46)
            .style(move |_theme| container::Style {
                background: Some(tint.into()),
                border: iced::Border::default().rounded(23),
                ..Default::default()
            });
        container(disc).center(54).into()
    }

    /// The 54x54 card tile: the app's real decoded icon when we have one,
    /// otherwise the tinted category disc. Clones a cheap (Arc-backed) handle
    /// out of state - never decodes in `view()`.
    fn icon_tile<'a>(
        &self,
        repo_name: &str,
        tint: Color,
        glyph: &'static str,
    ) -> Element<'a, Message> {
        if let Some(handle) = self.app_icons.get(repo_name) {
            return container(
                iced::widget::image(handle.clone())
                    .width(Length::Fixed(54.0))
                    .height(Length::Fixed(54.0))
                    .content_fit(iced::ContentFit::Contain)
                    .filter_method(iced::widget::image::FilterMethod::Nearest),
            )
            .width(54)
            .height(54)
            .into();
        }
        self.disc_tile(tint, glyph)
    }

    /// A quiet metadata pill (category / language / platform).
    fn chip<'a>(&self, label: String) -> Element<'a, Message> {
        container(
            text(label)
                .size(sz(11))
                .font(ui_font())
                .color(Palette::TEXT_DIMMER()),
        )
        .padding([2, 7])
        .style(|_theme| container::Style {
            border: iced::Border {
                color: Palette::BORDER_SUBTLE(),
                width: 1.0,
                radius: 6.0.into(),
            },
            ..Default::default()
        })
        .into()
    }

    /// Right-aligned install status for a Colony repo: Get / Installed / Update.
    /// Informational (the action lives on the detail page) so the whole card can
    /// stay a single button that opens the detail view.
    fn repo_status<'a>(&self, repo: &'a ColonyRepo) -> Element<'a, Message> {
        let (installed, cached_version) = self
            .install_status
            .get(&repo.name)
            .cloned()
            .unwrap_or((false, None));
        if !installed {
            // The grid's most prominent per-row signal used to say "Get" for
            // every uninstalled app, including ones with no build for this
            // platform - so the user clicked in expecting to install and hit
            // the detail page's dead end. The card already knows better: it
            // renders a chip per declared platform right next to it.
            let available = repo
                .manifest
                .release_files
                .contains_key(crate::github::current_platform_key());
            let (label, color) = if available {
                (crate::i18n::t("status_get"), Palette::ACCENT())
            } else {
                (
                    crate::i18n::t("status_unavailable"),
                    Palette::TEXT_DIMMEST(),
                )
            };
            return text(label).size(sz(12)).font(ui_font()).color(color).into();
        }
        let version = cached_version;
        if let Some(new_tag) = self.available_updates.get(&repo.name) {
            let head = row![
                text(DOT)
                    .size(sz(8))
                    .font(fonts::glyph_font())
                    .color(Palette::WARNING()),
                text(crate::i18n::t("status_update"))
                    .size(sz(12))
                    .font(ui_font())
                    .color(Palette::WARNING()),
            ]
            .spacing(6)
            .align_y(iced::Alignment::Center);
            let delta = text(format!(
                "{} → {}",
                version.as_deref().unwrap_or("?"),
                new_tag
            ))
            .size(sz(11))
            .font(ui_font())
            .color(Palette::TEXT_DIMMER());
            column![head, delta]
                .spacing(3)
                .align_x(iced::Alignment::End)
                .into()
        } else {
            let head = row![
                text(DOT)
                    .size(sz(8))
                    .font(fonts::glyph_font())
                    .color(Palette::SUCCESS()),
                text(crate::i18n::t("status_installed"))
                    .size(sz(12))
                    .font(ui_font())
                    .color(Palette::SUCCESS()),
            ]
            .spacing(6)
            .align_y(iced::Alignment::Center);
            let mut col = column![head].spacing(3).align_x(iced::Alignment::End);
            if let Some(v) = version {
                col = col.push(
                    text(v)
                        .size(sz(11))
                        .font(ui_font())
                        .color(Palette::TEXT_DIMMER()),
                );
            }
            col.into()
        }
    }

    /// Wrap card content in the shared card shell: a bordered box with a
    /// left accent rail in the app's tint (echoing the sidebar's selected item),
    /// plus hover/selected states. `selected` links the grid to the open detail.
    fn cell_shell<'a>(
        &self,
        content: Element<'a, Message>,
        on_press: Message,
        selected: bool,
        accent: Color,
    ) -> Element<'a, Message> {
        let bar_color = if selected { Palette::ACCENT() } else { accent };
        let bar = container(text(""))
            .width(4)
            .height(Fill)
            .style(move |_theme| container::Style {
                background: Some(bar_color.into()),
                border: iced::Border {
                    radius: iced::border::left(12.0),
                    ..Default::default()
                },
                ..Default::default()
            });
        let inner = row![
            bar,
            container(content)
                .padding([0, 15])
                .width(Fill)
                .height(Fill)
                .center_y(Fill)
        ]
        .height(Fill);
        button(inner)
            .on_press(on_press)
            .padding(0)
            .width(Fill)
            .height(Length::Fixed(sz(96)))
            .style(move |_theme, status| {
                let bg = match status {
                    _ if selected => Palette::BG_SELECTED(),
                    button::Status::Hovered => Palette::BG_CARD_HOVER(),
                    button::Status::Pressed => Palette::BG_CARD_PRESSED(),
                    _ => Palette::BG_CARD(),
                };
                button::Style {
                    background: Some(bg.into()),
                    text_color: Palette::TEXT_PRIMARY(),
                    border: iced::Border {
                        color: Palette::BORDER_SUBTLE(),
                        width: 1.0,
                        radius: 12.0.into(),
                    },
                    ..Default::default()
                }
            })
            .into()
    }

    pub(crate) fn view_content(&self) -> Element<'_, Message> {
        // Show Colony repo detail view if one is selected (resolved by name,
        // so a catalog refresh landing mid-view cannot swap the page to a
        // different app; a repo that vanished falls back to the grid).
        if let Some(repo) = self.active_repo() {
            return self.view_colony_detail(repo);
        }

        let search_input = text_input(&crate::i18n::t("search_placeholder"), &self.search_query)
            .on_input(Message::SearchChanged)
            .padding(12)
            .size(sz(16))
            .font(ui_font())
            .width(Fill)
            .style(|_theme, status| {
                let border = match status {
                    text_input::Status::Focused { .. } => Palette::ACCENT(),
                    _ => Palette::BORDER_SUBTLE(),
                };
                text_input::Style {
                    background: Palette::BG_INPUT().into(),
                    border: iced::Border {
                        color: border,
                        width: 1.0,
                        radius: 8.0.into(),
                    },
                    icon: Palette::TEXT_DIMMER(),
                    placeholder: Palette::TEXT_PLACEHOLDER(),
                    value: Palette::TEXT_PRIMARY(),
                    selection: Palette::BG_SELECTED(),
                }
            });
        let search = container(search_input)
            .id(crate::ui::tutorial::ID_SEARCH)
            .width(Fill);

        // Only the search result count lives here. `status_message` used to
        // share this row, which had two problems: it was the ONLY render site
        // for the status line (so uninstall, platform and release-notes errors
        // were invisible on the detail, settings and GitHub pages), and a long
        // raw transport error laid the Fill search input out at width zero.
        // It now renders as a footer in `App::view`, on every page.
        let status_text = if self.search_query.is_empty() {
            String::new()
        } else {
            let filtered_count =
                self.filtered_applications().len() + self.filtered_colony_repos().len();
            crate::i18n::t_fmt(
                "n_results_found",
                &[
                    ("count", &filtered_count.to_string()),
                    ("query", &self.search_query),
                ],
            )
        };

        // Show spinner indicator for async operations
        let spinner = if self.is_scanning || self.is_checking_updates || self.is_fetching_repos {
            text("\u{f110} ")
                .size(sz(12))
                .font(fonts::glyph_font())
                .color(Palette::ACCENT())
        } else {
            text("").size(sz(12))
        };

        let status = text(status_text)
            .size(sz(12))
            .font(ui_font())
            .color(Palette::TEXT_DIMMER());

        let mut header = row![search, spinner, status]
            .spacing(8)
            .align_y(iced::Alignment::Center);

        // One-click "Update all (N)" whenever updates are pending. Disabled
        // while a download runs - the queue chains off completions instead.
        if !self.available_updates.is_empty() {
            let label = crate::i18n::t_fmt(
                "update_all",
                &[("count", &self.available_updates.len().to_string())],
            );
            let btn = button(glyph_label("\u{f021}", label, 13, ui_font()))
                .padding([8, 14])
                .style(|_theme, status| {
                    let (bg, text_color) = theme::button_colors(
                        status,
                        Palette::BG_SELECTED(),
                        Palette::BG_CARD_HOVER(),
                        Palette::ACCENT(),
                    );
                    button::Style {
                        background: Some(bg.into()),
                        text_color,
                        border: iced::Border::default().rounded(6),
                        ..Default::default()
                    }
                });
            let btn = if self.is_downloading {
                btn
            } else {
                btn.on_press(Message::UpdateAll)
            };
            header = header.push(btn);
        }

        let app_grid = container(self.view_app_grid())
            .id(crate::ui::tutorial::ID_GRID)
            .width(Fill)
            .height(Fill);

        let content = column![header, container(text("")).height(16), app_grid]
            .spacing(8)
            .padding(24)
            .width(Fill);

        container(content)
            .style(|_theme| container::Style {
                background: Some(Palette::BG_PRIMARY().into()),
                ..Default::default()
            })
            .width(Fill)
            .height(Fill)
            .into()
    }

    pub(crate) fn view_app_grid(&self) -> Element<'_, Message> {
        let selected_section = self.sections.get(self.selected_section);
        let is_favorites = selected_section.map(|s| s.is_favorites).unwrap_or(false);
        let has_category_filter = selected_section.and_then(|s| s.category()).is_some();

        // If a category section is selected (not All/Favorites), show Colony repos for that category
        if has_category_filter && !is_favorites {
            let filtered_repos = self.filtered_colony_repos();
            if !filtered_repos.is_empty() {
                return self.view_colony_grid(&filtered_repos);
            }
        }

        // Show combined view for "All", "Favorites", or sections without category
        let is_combined = selected_section
            .map(|s| s.category().is_none() || s.is_favorites)
            .unwrap_or(true);

        let filtered: Vec<&Application> = self.filtered_applications();

        // Include Colony repos for combined sections (All, Favorites)
        let colony_repos = if is_combined {
            self.filtered_colony_repos()
        } else {
            Vec::new()
        };

        if filtered.is_empty() && colony_repos.is_empty() {
            let empty_msg = if !self.search_query.is_empty() {
                crate::i18n::t_fmt("no_results_for", &[("query", &self.search_query)])
            } else {
                crate::i18n::t("no_apps_found")
            };
            let mut empty = column![
                text("\u{f002}")
                    .size(sz(32))
                    .font(fonts::glyph_font())
                    .color(Palette::TEXT_DIMMEST()),
                container(text("")).height(12),
                text(empty_msg)
                    .size(sz(16))
                    .font(ui_font())
                    .color(Palette::TEXT_PLACEHOLDER()),
            ]
            .align_x(iced::Alignment::Center);

            // An empty store with no search query means the catalog fetch never
            // landed. Without a button here the only recovery was to sign in or
            // restart Colony - on a page whose whole pitch is that browsing
            // needs no account.
            if self.search_query.is_empty() && self.colony_repo_list.is_empty() {
                empty = empty.push(container(text("")).height(16)).push(
                    button(
                        text(crate::i18n::t("github_refresh"))
                            .size(sz(13))
                            .font(ui_font()),
                    )
                    .on_press_maybe(
                        (!self.is_fetching_repos).then_some(Message::GitHubRefreshRepos),
                    )
                    .padding([8, 16])
                    .style(move |_theme, status| {
                        crate::ui::theme::action_button_style(
                            status,
                            Palette::BTN_DEFAULT(),
                            Palette::BTN_HOVER(),
                            Palette::BTN_PRESSED(),
                        )
                    }),
                );
            }

            return container(empty)
                .width(Fill)
                .height(Fill)
                .center_x(Fill)
                .center_y(Fill)
                .into();
        }

        // Chunk cards into a grid whose column count adapts to the available
        // width (instead of a hardcoded 4), rebuilt via `responsive` on resize.
        iced::widget::responsive(move |size| {
            let cols = App::grid_columns(size.width);
            let mut all_cards: Vec<Element<'_, Message>> = Vec::new();
            for repo in &colony_repos {
                all_cards.push(self.view_colony_card(repo));
            }
            for app in &filtered {
                all_cards.push(self.view_app_card(app));
            }
            scrollable(build_card_grid(all_cards, cols))
                .height(Fill)
                .into()
        })
        .into()
    }

    pub(crate) fn view_colony_grid<'a>(&'a self, repos: &[&'a ColonyRepo]) -> Element<'a, Message> {
        if repos.is_empty() {
            return container(
                text(crate::i18n::t("no_apps_found"))
                    .size(sz(16))
                    .color(Palette::TEXT_PLACEHOLDER()),
            )
            .width(Fill)
            .height(Fill)
            .center_x(Fill)
            .center_y(Fill)
            .into();
        }

        let repos: Vec<&'a ColonyRepo> = repos.to_vec();
        iced::widget::responsive(move |size| {
            let cols = App::grid_columns(size.width);
            let mut cards: Vec<Element<'_, Message>> = Vec::new();
            for repo in &repos {
                cards.push(self.view_colony_card(repo));
            }
            scrollable(build_card_grid(cards, cols)).height(Fill).into()
        })
        .into()
    }

    pub(crate) fn view_colony_card<'a>(&'a self, repo: &'a ColonyRepo) -> Element<'a, Message> {
        let category = AppCategory::from_name(&repo.manifest.category);
        let tint = theme::app_tint(&repo.name);
        let tile = self.icon_tile(&repo.name, tint, category.glyph());

        let name = text(repo.display_name())
            .size(sz(15))
            .font(ui_font_medium())
            .color(Palette::TEXT_PRIMARY());

        // One-line summary so every card keeps a uniform, aligned height.
        let summary = card_summary(&repo.description);
        let desc: Element<'a, Message> = if summary.is_empty() {
            container(text("")).into()
        } else {
            container(
                // One line, cut at the edge: a wrapped second line would show
                // only the top of its letters.
                text(summary)
                    .size(sz(12))
                    .font(ui_font())
                    .wrapping(iced::widget::text::Wrapping::None)
                    .color(Palette::TEXT_SECONDARY()),
            )
            .width(Fill)
            .max_height(sz(12) * 1.6)
            .clip(true)
            .into()
        };

        // Chip row: category, language, present platforms.
        let mut chips =
            row![self.chip(crate::i18n::section_display_name(&repo.manifest.category))].spacing(7);
        if !repo.language.is_empty() && repo.language != "Unknown" {
            chips = chips.push(self.chip(repo.language.clone()));
        }
        for plat in repo.manifest.release_files.keys() {
            chips = chips.push(self.chip(crate::state::capitalize_platform(plat)));
        }

        let mid = column![name, desc, chips].spacing(6).width(Fill);

        let status = container(self.repo_status(repo))
            .width(Length::Fixed(136.0 * colony_ui::font_scale()))
            .align_x(iced::alignment::Horizontal::Right);

        let content = row![tile, mid, status]
            .spacing(15)
            .align_y(iced::Alignment::Center)
            .width(Fill);

        let selected = self.active_colony_repo.as_deref() == Some(repo.name.as_str())
            || self.keyboard_cursor.as_deref() == Some(&format!("repo:{}", repo.name));
        self.cell_shell(
            content.into(),
            Message::ColonyRepoSelected(repo.name.clone()),
            selected,
            tint,
        )
    }

    /// The same card visuals as `cell_shell`, WITHOUT being one giant button:
    /// local app rows carry explicit controls instead, so a stray click on
    /// the row cannot launch a program.
    fn cell_shell_static<'a>(
        &self,
        content: Element<'a, Message>,
        accent: Color,
        selected: bool,
    ) -> Element<'a, Message> {
        let bar = container(text(""))
            .width(4)
            .height(Fill)
            .style(move |_theme| container::Style {
                background: Some(accent.into()),
                border: iced::Border {
                    radius: iced::border::left(12.0),
                    ..Default::default()
                },
                ..Default::default()
            });
        let inner = row![
            bar,
            container(content)
                .padding([0, 15])
                .width(Fill)
                .height(Fill)
                .center_y(Fill)
        ]
        .height(Fill);
        container(inner)
            .width(Fill)
            .height(Length::Fixed(sz(96)))
            .style(move |_theme| container::Style {
                background: Some(
                    if selected {
                        Palette::BG_SELECTED()
                    } else {
                        Palette::BG_CARD()
                    }
                    .into(),
                ),
                border: iced::Border {
                    color: if selected {
                        Palette::ACCENT()
                    } else {
                        Palette::BORDER_SUBTLE()
                    },
                    width: 1.0,
                    radius: 12.0.into(),
                },
                ..Default::default()
            })
            .into()
    }

    pub(crate) fn view_app_card(&self, app: &Application) -> Element<'_, Message> {
        let tint = theme::app_tint(&app.name);
        let tile = self.disc_tile(tint, app.category.glyph());

        let name = text(app.name.clone())
            .size(sz(15))
            .font(ui_font_medium())
            .color(Palette::TEXT_PRIMARY());

        let category = crate::i18n::section_display_name(&format!("{:?}", app.category));
        let chips = row![self.chip(category)].spacing(7);
        let mid = column![name, chips].spacing(6).width(Fill);

        // Favorites were a dead feature for local apps: the section filtered
        // on them but nothing could ever star one.
        let is_fav = self.is_favorite(&app.name);
        let star_font = if is_fav {
            fonts::icon_font()
        } else {
            fonts::icon_font_regular()
        };
        let star_btn = button(
            text("\u{f005}")
                .size(sz(14))
                .font(star_font)
                .color(if is_fav {
                    Palette::WARNING()
                } else {
                    Palette::TEXT_DIM()
                }),
        )
        .on_press(Message::ToggleFavorite(app.name.clone()))
        .padding([8, 10])
        .style(|_theme, status| {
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

        // Launching is an explicit button, not the whole row: an accidental
        // click on a full-width card used to start the program immediately.
        let launch_btn = button(glyph_label(
            "\u{f04b}",
            crate::i18n::t("launch_action"),
            13,
            ui_font(),
        ))
        .on_press(Message::LaunchApp(app.exec.clone()))
        .padding([8, 14])
        .style(move |_theme, status| {
            crate::ui::theme::action_button_style(
                status,
                Palette::BG_SELECTED(),
                Palette::BTN_SUCCESS_HOVER(),
                Palette::BTN_SUCCESS_PRESSED(),
            )
        });

        let status = container(
            row![star_btn, launch_btn]
                .spacing(6)
                .align_y(iced::Alignment::Center),
        )
        .width(Length::Fixed(170.0 * colony_ui::font_scale()))
        .align_x(iced::alignment::Horizontal::Right);

        let content = row![tile, mid, status]
            .spacing(15)
            .align_y(iced::Alignment::Center)
            .width(Fill);

        let selected = self.keyboard_cursor.as_deref() == Some(&format!("app:{}", app.name));
        self.cell_shell_static(content.into(), tint, selected)
    }
}

#[cfg(test)]
mod tests {
    use super::card_summary;

    #[test]
    fn a_centred_header_is_not_the_summary() {
        let readme = "<div align=\"center\">\n\n<picture>\n  <img src=\"logo.png\" alt=\"Shift\">\n</picture>\n\n\
                      # Shift\n\n[![License](https://img.shields.io/x)](LICENSE)\n\n\
                      **A fast, local image viewer.**\n\n</div>\n\nMore text.";
        assert_eq!(card_summary(readme), "A fast, local image viewer.");
        assert_eq!(card_summary("Plain `text` first."), "Plain text first.");
        assert_eq!(card_summary("<div>\n</div>"), "");
    }

    /// Regression: only the first line was taken, so a wrapped sentence stopped
    /// in the middle: "asks before a program reaches the".
    #[test]
    fn a_wrapped_sentence_is_taken_whole() {
        let readme = "# Firewall\n\nA firewall that asks before a program reaches the\n\
                      network, and remembers. It has a tray icon.\n\nMore text.";
        assert_eq!(
            card_summary(readme),
            "A firewall that asks before a program reaches the network, and remembers."
        );
        assert_eq!(
            card_summary("A client, e.g. for chat, from v0.1.0 on\n## Next"),
            "A client, e.g. for chat, from v0.1.0 on"
        );
        assert_eq!(card_summary("One. Two."), "One.");
    }
}
