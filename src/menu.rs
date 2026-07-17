// e:\NeedtobeEnglish\RustProjects\fromZQY\spider_solitaire\src\menu.rs
//! 主菜单

use crate::difficulty::{Difficulty, DIFFICULTIES};
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Mesh, Rect, Text};
use ggez::{Context, GameResult};

/// 菜单操作类型
#[derive(Debug)]
pub enum MenuAction {
    StartGame(Difficulty),
    ViewLeaderboard,
}

const MENU_BTN_W: f32 = 200.0;
const MENU_BTN_H: f32 = 60.0;
const MENU_BTN_GAP: f32 = 25.0;

pub fn draw_menu(ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
    let (w, h) = ctx.gfx.drawable_size();
    let start_x = (w - MENU_BTN_W) / 2.0;
    let start_y = h * 0.3;



    let title=Text::new("Memory Match");
    canvas.draw(&title, DrawParam::new()
        .dest([w / 2.0-50.0, h * 0.15])
        .offset([0.5, 0.5])
        .scale([2.0, 2.0])
        .color(Color::WHITE));

/*
    let start_x_title=(w - MENU_TITLE_W) / 2.0;

    let rect = Rect::new(start_x_title, start_y/2.0, MENU_TITLE_W, 80.0);
    let color = Color::from_rgba(100, 150, 200, 128);  // RGBA: 红,绿,蓝,透明度(0-255)
    let mesh = Mesh::new_rectangle(ctx, DrawMode::fill(), rect, color)?;
    canvas.draw(&mesh, DrawParam::new());

    // 2. 在矩形中央绘制文字
    // 文字位置 = 矩形中心坐标
    let text_x = start_x_title + MENU_TITLE_W / 2.0;
    let text_y = start_y/2.0 + 40.0;
    
    canvas.draw(&title, DrawParam::new()
        .dest([text_x, text_y])
        .offset([0.5, 0.5])  // 文字中心对齐到目标坐标
        .color(Color::WHITE));
    //标题背景
*/
    // 难度按钮
    for (i, &diff) in DIFFICULTIES.iter().enumerate() {
        let x = start_x;
        let y = start_y + i as f32 * (MENU_BTN_H + MENU_BTN_GAP);

        // 按钮背景
        let rect = Mesh::new_rectangle(ctx, DrawMode::fill(), Rect::new(0.0, 0.0, MENU_BTN_W, MENU_BTN_H), diff.color())?;
        canvas.draw(&rect, DrawParam::new().dest([x, y]));

        // 按钮文字
        let label = Text::new(format!("{} ({})", diff.name(), diff.pair_count()));
        canvas.draw(&label, DrawParam::new()
            .dest([x + MENU_BTN_W / 2.0, y + MENU_BTN_H / 2.0])
            .offset([0.5, 0.5])
            .color(Color::BLACK));
    }

    // 排行榜按钮（浅蓝色底黑色字）
    let leaderboard_y = start_y + DIFFICULTIES.len() as f32 * (MENU_BTN_H + MENU_BTN_GAP) + 20.0;
    let leaderboard_rect = Mesh::new_rectangle(ctx, DrawMode::fill(), 
        Rect::new(0.0, 0.0, MENU_BTN_W, MENU_BTN_H), Color::from_rgb(153, 196, 210))?;
    canvas.draw(&leaderboard_rect, DrawParam::new().dest([start_x, leaderboard_y]));

    let leaderboard_label = Text::new("Ranking");
    canvas.draw(&leaderboard_label, DrawParam::new()
        .dest([start_x + MENU_BTN_W / 2.0, leaderboard_y + MENU_BTN_H / 2.0])
        .offset([0.5, 0.5])
        .color(Color::BLACK));

    Ok(())
}

pub fn handle_menu_click(w: f32, h: f32, x: f32, y: f32) -> Option<MenuAction> {
    let start_x = (w - MENU_BTN_W) / 2.0;
    let start_y = h * 0.3;

    // 检查难度按钮
    for (i, &diff) in DIFFICULTIES.iter().enumerate() {
        let btn_x = start_x;
        let btn_y = start_y + i as f32 * (MENU_BTN_H + MENU_BTN_GAP);

        if x >= btn_x && x < btn_x + MENU_BTN_W && y >= btn_y && y < btn_y + MENU_BTN_H {
            return Some(MenuAction::StartGame(diff));
        }
    }

    // 检查排行榜按钮
    let leaderboard_y = start_y + DIFFICULTIES.len() as f32 * (MENU_BTN_H + MENU_BTN_GAP) + 20.0;
    if x >= start_x && x < start_x + MENU_BTN_W && y >= leaderboard_y && y < leaderboard_y + MENU_BTN_H {
        return Some(MenuAction::ViewLeaderboard);
    }

    None
}