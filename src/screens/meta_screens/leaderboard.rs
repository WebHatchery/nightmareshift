//! Complete, touch-accessible pages of run records and achievements.

use crate::data::GameData;
use crate::state::PlayerStats;
use crate::ui::{
    colors, draw_glass_button, draw_noir_city_background, draw_ui_text, draw_wrapped_text, fonts,
    UiAction, UiRect,
};
use macroquad::prelude::*;

/// Navigation belongs to the game, not the renderer or the saved progression.
#[derive(Default)]
pub struct RecordsView {
    pub achievements: bool,
    pub page: usize,
}

struct RecordCard {
    heading: String,
    description: String,
    extra: Option<String>,
    accent: Color,
}

fn record_cards(stats: &PlayerStats, data: &GameData, achievements: bool) -> Vec<RecordCard> {
    let labels = &data.localization.ui.meta.leaderboard;
    if achievements {
        stats
            .achievements
            .iter()
            .map(|achievement| {
                let unlocked = stats.is_achievement_unlocked(&achievement.id);
                let progress = (!unlocked)
                    .then(|| stats.achievement_progress(&achievement.id))
                    .flatten();
                let reward = data.rewards.for_achievement(&achievement.id).describe();
                let extra = match (progress, reward) {
                    (Some(progress), Some(reward)) => Some(format!("{progress}  |  {reward}")),
                    (Some(only), None) | (None, Some(only)) => Some(only),
                    (None, None) => None,
                };
                RecordCard {
                    heading: format!(
                        "{} | {}",
                        achievement.name,
                        if unlocked {
                            &labels.unlocked
                        } else {
                            &labels.locked
                        }
                    ),
                    description: achievement.description.clone(),
                    extra,
                    accent: if unlocked {
                        colors::FUEL_GOOD
                    } else {
                        colors::CAB_YELLOW
                    },
                }
            })
            .collect()
    } else {
        stats
            .leaderboard
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                let score = labels
                    .score_entry
                    .replacen("{}", &(index + 1).to_string(), 1)
                    .replacen("{}", &entry.score.to_string(), 1);
                RecordCard {
                    heading: format!(
                        "{score} | {}",
                        if entry.survived {
                            &labels.survived
                        } else {
                            &labels.lost_shift
                        }
                    ),
                    description: labels
                        .details
                        .replacen("{}", &entry.passengers_transported.to_string(), 1)
                        .replacen("{}", &entry.difficulty_level.to_string(), 1)
                        .replacen("{}", &entry.rules_violated.to_string(), 1)
                        .replacen("{}", &entry.date, 1)
                        .trim()
                        .to_string(),
                    extra: None,
                    accent: if entry.survived {
                        colors::FUEL_GOOD
                    } else {
                        colors::FUEL_CRITICAL
                    },
                }
            })
            .collect()
    }
}

fn paragraph_height(text: &str, width: f32, size: f32, scale: f32) -> f32 {
    macroquad_toolkit::ui::wrap_text(text, width / scale, size).len() as f32 * (size + 6.0) * scale
}

impl RecordCard {
    fn height(&self, width: f32, scale: f32) -> f32 {
        let width = width - 32.0;
        24.0 + paragraph_height(&self.heading, width, fonts::SIZE_LG, scale)
            + paragraph_height(&self.description, width, fonts::SIZE_MD, scale)
            + self.extra.as_ref().map_or(0.0, |extra| {
                paragraph_height(extra, width, fonts::SIZE_MD, scale)
            })
    }

    fn draw(&self, rect: UiRect, scale: f32) {
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, colors::GLASS);
        draw_rectangle(rect.x, rect.y, 3.0, rect.h, self.accent);
        let text_x = rect.x + 16.0;
        let width = rect.w - 32.0;
        let y = draw_wrapped_text(
            &self.heading,
            (text_x, rect.y + 12.0 + fonts::SIZE_LG * scale),
            width,
            fonts::SIZE_LG,
            fonts::SIZE_LG + 6.0,
            self.accent,
            0,
        );
        let bottom = draw_wrapped_text(
            &self.description,
            (text_x, y),
            width,
            fonts::SIZE_MD,
            fonts::SIZE_MD + 6.0,
            colors::TEXT_PRIMARY,
            0,
        );
        if let Some(extra) = &self.extra {
            draw_wrapped_text(
                extra,
                (text_x, bottom),
                width,
                fonts::SIZE_MD,
                fonts::SIZE_MD + 6.0,
                colors::ACCENT_GOLD,
                0,
            );
        }
    }
}

/// Draw one complete page, reserving navigation space before laying out rows.
pub fn draw_leaderboard(
    stats: &PlayerStats,
    game_data: Option<&GameData>,
    view: &RecordsView,
) -> UiAction {
    draw_noir_city_background();
    let Some(data) = game_data else {
        return UiAction::None;
    };
    let labels = &data.localization.ui.meta.leaderboard;
    let scale = stats.accessibility.text_scale();
    let width = (screen_width() - 48.0).min(1200.0);
    let x = (screen_width() - width) / 2.0;
    draw_ui_text(&labels.title, x, 38.0, fonts::SIZE_LG, colors::CAB_YELLOW);

    let unlocked = stats
        .achievements
        .iter()
        .filter(|entry| stats.is_achievement_unlocked(&entry.id))
        .count();
    let tabs = [
        (
            false,
            format!("{} ({})", labels.top_runs, stats.leaderboard.len()),
        ),
        (
            true,
            format!(
                "{} ({}/{})",
                labels.achievements,
                unlocked,
                stats.achievements.len()
            ),
        ),
    ];
    for (index, (achievements, label)) in tabs.iter().enumerate() {
        if draw_glass_button(
            UiRect::new(
                x + index as f32 * (width + 12.0) / 2.0,
                56.0,
                (width - 12.0) / 2.0,
                48.0,
            ),
            label,
            if *achievements == view.achievements {
                colors::CAB_YELLOW
            } else {
                colors::BORDER_DIM
            },
            true,
        ) {
            return UiAction::SelectRecordsTab(*achievements);
        }
    }

    let content_top = 120.0;
    let navigation_y = screen_height() - 60.0;
    let available_height = navigation_y - content_top - 12.0;
    let cards = record_cards(stats, data, view.achievements);
    // Measure complete paragraphs at the current width and text scale. Use
    // the tallest card so page boundaries stay stable within this layout.
    let card_height = cards
        .iter()
        .map(|card| card.height(width, scale))
        .fold(80.0_f32, f32::max);
    let per_page = ((available_height + 12.0) / (card_height + 12.0))
        .floor()
        .max(1.0) as usize;
    let page_count = cards.len().div_ceil(per_page).max(1);
    let page = view.page.min(page_count - 1);
    if cards.is_empty() && !view.achievements {
        draw_wrapped_text(
            &labels.no_runs,
            (x + 16.0, content_top + 32.0),
            width - 32.0,
            fonts::SIZE_MD,
            22.0,
            colors::TEXT_SECONDARY,
            0,
        );
    }
    for (row, card) in cards
        .iter()
        .skip(page * per_page)
        .take(per_page)
        .enumerate()
    {
        card.draw(
            UiRect::new(
                x,
                content_top + row as f32 * (card_height + 12.0),
                width,
                card_height,
            ),
            scale,
        );
    }

    if draw_glass_button(
        UiRect::new(x, navigation_y, 180.0, 48.0),
        &labels.previous_page,
        colors::ACCENT_SKY,
        page > 0,
    ) {
        return UiAction::RecordsPage(page.saturating_sub(1));
    }
    draw_ui_text(
        &format!("{} / {}", page + 1, page_count),
        x + 196.0,
        navigation_y + 30.0,
        fonts::SIZE_MD,
        colors::TEXT_SECONDARY,
    );
    if draw_glass_button(
        UiRect::new(x + width - 180.0, navigation_y, 180.0, 48.0),
        &labels.next_page,
        colors::ACCENT_SKY,
        page + 1 < page_count,
    ) {
        return UiAction::RecordsPage(page + 1);
    }
    if draw_glass_button(
        UiRect::new(screen_width() / 2.0 - 108.0, navigation_y, 216.0, 48.0),
        &data.localization.ui.common.back_button,
        colors::CAB_YELLOW,
        true,
    ) {
        return UiAction::ReturnToMenu;
    }
    UiAction::None
}
