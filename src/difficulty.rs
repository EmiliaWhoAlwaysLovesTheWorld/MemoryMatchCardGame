// e:\NeedtobeEnglish\RustProjects\fromZQY\spider_solitaire\src\difficulty.rs
//! 难度配置

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    pub fn cols(&self) -> usize {
        match self {
            Difficulty::Easy => 4,   // 4行 × 4列 = 16张牌 = 8对
            Difficulty::Medium => 6, // 4行 × 6列 = 24张牌 = 12对
            Difficulty::Hard => 9,   // 4行 × 9列 = 36张牌 = 18对
        }
    }

    pub fn rows(&self) -> usize {
        match self {
            Difficulty::Easy => 4,
            Difficulty::Medium => 4,
            Difficulty::Hard => 4,
        }
    }

    pub fn pair_count(&self) -> usize {
        match self {
            Difficulty::Easy => 8,
            Difficulty::Medium => 12,
            Difficulty::Hard => 18,
        }
    }

    pub fn card_count(&self) -> usize {
        self.pair_count() * 2
    }

    pub fn name(&self) -> &str {
        match self {
            Difficulty::Easy => "Easy",
            Difficulty::Medium => "Medium",
            Difficulty::Hard => "Hard",
        }
    }

    pub fn color(&self) -> ggez::graphics::Color {
        match self {
            
            Difficulty::Easy => ggez::graphics::Color::from_rgba(170, 253, 220,200),   // Green
            Difficulty::Medium => ggez::graphics::Color::from_rgba(246, 235, 145,200), // Yellow
            Difficulty::Hard => ggez::graphics::Color::from_rgba(254, 179, 171,200),   // Red
            // Difficulty::Easy => ggez::graphics::Color::from_rgb(46, 204, 113),   // Green
            // Difficulty::Medium => ggez::graphics::Color::from_rgb(241, 196, 15), // Yellow
            // Difficulty::Hard => ggez::graphics::Color::from_rgb(231, 76, 60),   // Red
        }
    }
}

pub const DIFFICULTIES: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard];