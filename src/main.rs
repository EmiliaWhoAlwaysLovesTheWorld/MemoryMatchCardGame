// e:\NeedtobeEnglish\RustProjects\fromZQY\spider_solitaire\src\main.rs
//! 翻牌配对游戏入口

mod card;
mod difficulty;
mod game;
mod leaderboard;
mod menu;
mod audio; // 新增音频模块

use ggez::{conf, ContextBuilder, GameResult};
use game::Game;

fn main() -> GameResult {
    let (mut ctx, event_loop) = ContextBuilder::new("memory_match", "author")
        .window_mode(conf::WindowMode::default().dimensions(1440.0, 960.0))
        .build()?;

    let game = Game::new(&mut ctx)?;
    ggez::event::run(ctx, event_loop, game)
}