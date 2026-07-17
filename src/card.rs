// e:\NeedtobeEnglish\RustProjects\fromZQY\spider_solitaire\src\card.rs
//! 卡牌类型与图片加载

use ggez::graphics::{Color, Image};
use ggez::{Context, GameResult};
use std::collections::HashMap;
use std::path::Path;

pub const CARD_W: f32 = 140.0;
pub const CARD_H: f32 = 196.0;
pub const GAP: f32 = 16.0;
pub const FLIP_TIME: f32 = 0.35;
pub const MISMATCH_WAIT: f32 = 1.0;

const BACK_FILE: &str = "Background.png";
// 修复：使用const可用的Color::new
const DEFAULT_CARD_COLOR: Color = Color::new(60.0 / 255.0, 80.0 / 255.0, 120.0 / 255.0, 1.0);

// 所有可用的扑克牌图片（按花色+点数顺序）
const ALL_CARD_FILES: [&str; 52] = [
    // 黑桃
    "SpadeA.png", "Spade2.png", "Spade3.png", "Spade4.png", "Spade5.png",
    "Spade6.png", "Spade7.png", "Spade8.png", "Spade9.png", "Spade10.png",
    "SpadeJ.png", "SpadeQ.png", "SpadeK.png",
    // 红心
    "HeartA.png", "Heart2.png", "Heart3.png", "Heart4.png", "Heart5.png",
    "Heart6.png", "Heart7.png", "Heart8.png", "Heart9.png", "Heart10.png",
    "HeartJ.png", "HeartQ.png", "HeartK.png",
    // 方块
    "DiamondA.png", "Diamond2.png", "Diamond3.png", "Diamond4.png", "Diamond5.png",
    "Diamond6.png", "Diamond7.png", "Diamond8.png", "Diamond9.png", "Diamond10.png",
    "DiamondJ.png", "DiamondQ.png", "DiamondK.png",
    // 梅花
    "ClubA.png", "Club2.png", "Club3.png", "Club4.png", "Club5.png",
    "Club6.png", "Club7.png", "Club8.png", "Club9.png", "Club10.png",
    "ClubJ.png", "ClubQ.png", "ClubK.png",
];

#[derive(Clone, Copy, PartialEq)]
pub enum CardState {
    Hidden,
    Flipping(f32),
    Shown,
    Unflipping(f32),
    Matched,
}

#[derive(Clone, Copy)]
pub struct Card {
    pub pair_id: usize,
    pub state: CardState,
}

/// 加载指定数量的牌面图片（从 ALL_CARD_FILES 前 n 张）
pub fn load_card_images(ctx: &mut Context, count: usize) -> GameResult<HashMap<usize, Image>> {
    let mut map = HashMap::new();
    // CARGO_MANIFEST_DIR = card_game 项目根目录
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    // 修复路径：直接拼接根目录下的 card 文件夹，不再向上跳转、不硬编码项目名
    let card_dir = Path::new(manifest_dir).join("card");

    // 限制最多加载52张，防止越界
    let load_num = count.min(ALL_CARD_FILES.len());
    let files = ALL_CARD_FILES.iter().take(load_num);

    for (i, fname) in files.enumerate() {
        let p = card_dir.join(fname);
        // 打印错误日志，不再静默失败
        match std::fs::read(&p) {
            Ok(bytes) => match Image::from_bytes(ctx, &bytes) {
                Ok(img) => {
                    map.insert(i, img);
                }
                Err(e) => eprintln!("卡牌图片解析失败 {}: {}", p.display(), e),
            },
            Err(e) => eprintln!("找不到卡牌图片 {}: {}", p.display(), e),
        }
    }
    Ok(map)
}

/// 加载牌背图片
pub fn load_back_image(ctx: &mut Context) -> GameResult<Image> {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let card_dir = Path::new(manifest_dir).join("card");
    let back_path = card_dir.join(BACK_FILE);

    let image = match std::fs::read(&back_path) {
        Ok(bytes) => match Image::from_bytes(ctx, &bytes) {
            Ok(img) => img,
            Err(e) => {
                eprintln!("牌背图片解析失败 {}: {}", back_path.display(), e);
                Image::from_color(ctx, CARD_W as u32, CARD_H as u32, Some(DEFAULT_CARD_COLOR))
            }
        },
        Err(e) => {
            eprintln!("找不到牌背图片 {}: {}", back_path.display(), e);
            Image::from_color(ctx, CARD_W as u32, CARD_H as u32, Some(DEFAULT_CARD_COLOR))
        }
    };
    Ok(image)
}