//! UI 绘制工具

use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, MeshBuilder, Rect};
use ggez::{Context, GameResult};

/// 默认圆角半径
pub const DEFAULT_RADIUS: f32 = 10.0;

/// 绘制圆角矩形按钮
///
/// 在指定位置 (x, y) 绘制宽 w、高 h、颜色 color 的圆角矩形
pub fn draw_rounded_rect(
    ctx: &mut Context,
    canvas: &mut Canvas,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: Color,
) -> GameResult {
    draw_rounded_rect_radius(ctx, canvas, x, y, w, h, DEFAULT_RADIUS, color)
}

/// 绘制圆角矩形按钮（自定义圆角半径）
pub fn draw_rounded_rect_radius(
    ctx: &mut Context,
    canvas: &mut Canvas,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    color: Color,
) -> GameResult {
    let mesh = MeshBuilder::new()
        .rounded_rectangle(DrawMode::fill(), Rect::new(0.0, 0.0, w, h), radius, color)?
        .build(ctx)?;
    canvas.draw(&mesh, DrawParam::new().dest([x, y]));
    Ok(())
}