//! 主菜单

use crate::difficulty::{Difficulty, DIFFICULTIES};
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Image, Mesh, Rect, Text};
use ggez::{Context, GameResult};

// 加载菜单背景图
fn load_menu_background(ctx: &mut Context) -> Option<Image> {
    // 从 resources/images/ 目录加载新的背景图
    let image_data = include_bytes!("../resources/images/mainmenubg.png");
    match Image::from_bytes(ctx, image_data) {
        Ok(img) => {
            Some(img)
        }
        Err(e) => {
            println!("❌ 菜单背景图加载失败: {}", e);
            None
        }
    }
}

/// 菜单操作类型
#[derive(Debug)]
pub enum MenuAction {
    StartGame(Difficulty),
    ViewLeaderboard,
}

// 基准尺寸（原来1024×768窗口下的固定值）
const BASE_W: f32 = 1024.0;
const BASE_H: f32 = 768.0;
const MENU_BTN_W: f32 = 200.0;
const MENU_BTN_H: f32 = 60.0;
const MENU_BTN_GAP: f32 = 25.0;

pub fn draw_menu(ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
    let (w, h) = ctx.gfx.drawable_size();
    let scale = w / BASE_W;

    // ✅ 绘制菜单背景图
    let menu_bg = load_menu_background(ctx);
    if let Some(bg) = menu_bg {
        let scale_x = w / bg.width() as f32;
        let scale_y = h / bg.height() as f32;
        canvas.draw(
            &bg,
            DrawParam::new()
                .dest([w / 2.0, h / 2.0])
                .offset([0.5, 0.5])
                .scale([scale_x, scale_y])
        );
    }

    let btn_w = MENU_BTN_W * scale;
    let btn_h = MENU_BTN_H * scale;
    let btn_gap = MENU_BTN_GAP * scale;
    let start_x = (w - btn_w) / 2.0;
    let start_y = h * 0.3;


    // 背景图自带标题了，不需要这一段了
    // let title = Text::new("Memory Match");
    // canvas.draw(&title, DrawParam::new()
    //     .dest([w / 2.0 - 100.0, h * 0.15])
    //     .offset([0.5, 0.5])
    //     .scale([2.0 * scale, 2.0 * scale])
    //     .color(Color::WHITE));


    for (i, &diff) in DIFFICULTIES.iter().enumerate() {
        let x = start_x;
        let y = start_y + i as f32 * (btn_h + btn_gap);

        let rect = Mesh::new_rectangle(ctx, DrawMode::fill(), Rect::new(0.0, 0.0, btn_w, btn_h), diff.color())?;
        canvas.draw(&rect, DrawParam::new().dest([x, y]));

        let label = Text::new(format!("{} ({})", diff.name(), diff.pair_count()));
        let label_size = label.measure(ctx)?;
        let label_w = label_size.x * scale;
        let label_h = label_size.y * scale;
        canvas.draw(&label, DrawParam::new()
            .dest([x + (btn_w - label_w) / 2.0, y + (btn_h - label_h) / 2.0])
            .scale([scale, scale])
            .color(Color::BLACK));
    }

    let leaderboard_y = start_y + DIFFICULTIES.len() as f32 * (btn_h + btn_gap) + 20.0 * scale;
    let leaderboard_rect = Mesh::new_rectangle(ctx, DrawMode::fill(),
        Rect::new(0.0, 0.0, btn_w, btn_h), Color::from_rgba(153, 196, 210,200))?;
    canvas.draw(&leaderboard_rect, DrawParam::new().dest([start_x, leaderboard_y]));

    let leaderboard_label = Text::new("Ranking");
    let leaderboard_label_size = leaderboard_label.measure(ctx)?;
    let leaderboard_label_w = leaderboard_label_size.x * scale;
    let leaderboard_label_h = leaderboard_label_size.y * scale;
    canvas.draw(&leaderboard_label, DrawParam::new()
        .dest([start_x + (btn_w - leaderboard_label_w) / 2.0, leaderboard_y + (btn_h - leaderboard_label_h) / 2.0])
        .scale([scale, scale])
        .color(Color::BLACK));

    Ok(())
}

pub fn handle_menu_click(w: f32, h: f32, x: f32, y: f32) -> Option<MenuAction> {
    let scale = w / BASE_W;
    let btn_w = MENU_BTN_W * scale;
    let btn_h = MENU_BTN_H * scale;
    let btn_gap = MENU_BTN_GAP * scale;
    let start_x = (w - btn_w) / 2.0;
    let start_y = h * 0.3;

    for (i, &diff) in DIFFICULTIES.iter().enumerate() {
        let btn_x = start_x;
        let btn_y = start_y + i as f32 * (btn_h + btn_gap);

        if x >= btn_x && x < btn_x + btn_w && y >= btn_y && y < btn_y + btn_h {
            return Some(MenuAction::StartGame(diff));
        }
    }

    let leaderboard_y = start_y + DIFFICULTIES.len() as f32 * (btn_h + btn_gap) + 20.0 * scale;
    if x >= start_x && x < start_x + btn_w && y >= leaderboard_y && y < leaderboard_y + btn_h {
        return Some(MenuAction::ViewLeaderboard);
    }

    None
}