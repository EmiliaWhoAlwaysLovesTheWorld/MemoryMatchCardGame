// e:\NeedtobeEnglish\RustProjects\fromZQY\spider_solitaire\src\game.rs
//! 游戏核心逻辑与状态机

use crate::card::{Card, CardState, CARD_W, CARD_H, GAP, FLIP_TIME, MISMATCH_WAIT, load_card_images, load_back_image};
use crate::difficulty::Difficulty;
use crate::leaderboard::Leaderboard;
use ggez::event::{EventHandler, MouseButton};
use ggez::input::keyboard::{KeyCode, KeyInput};
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Image, Mesh, Rect, Text};
use ggez::{Context, GameResult};
use std::collections::HashMap;
use std::time::Instant;
use crate::audio::BgmPlayer;

// 加载翻牌界面的背景图
fn load_background_image(ctx: &mut Context) -> Option<Image> {
    // ✅ 方法1：使用 include_bytes! 嵌入图片（最可靠）
    println!("🔄 尝试用 include_bytes! 加载...");
    let image_data = include_bytes!("background.png");
    match Image::from_bytes(ctx, image_data) {
        Ok(img) => {
            println!("✅ 加载游戏背景图成功（嵌入方式）");
            return Some(img);
        }
        Err(e) => {
            println!("❌ 嵌入加载失败: {}", e);
        }
    }
    
    // 方法2：尝试文件系统路径
    let paths = [
        "/images/background.png",
        "resources/images/background.png",
        "images/background.png",
        "./images/background.png",
        "background.png",
        "../background.png",
    ];
    
    for path in paths {
        println!("🔍 尝试加载: {}", path);
        if let Ok(img) = Image::from_path(ctx, path) {
            println!("✅ 加载游戏背景图: {}", path);
            return Some(img);
        }
    }
    
    println!("⚠️ 找不到游戏背景图，使用默认颜色");
    None
}

/// 加载排行榜背景图
fn load_leaderboard_background(ctx: &mut Context) -> Option<Image> {
    // 从 resources/images/ 目录加载排行榜背景图
    let image_data = include_bytes!("../resources/images/rankingbg1.png");
    match Image::from_bytes(ctx, image_data) {
        Ok(img) => {
            Some(img)
        }
        Err(e) => {
            println!("❌ 排行榜背景图加载失败: {}", e);
            None
        }
    }
}

/// 加载菜单背景图
fn load_menu_background(ctx: &mut Context) -> Option<Image> {
    // 从 resources/images/ 目录加载菜单背景图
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
pub enum GameState {
    Menu,
    Playing,
    Paused,          // 暂停中
    Win,
    NameInput,       // 输入名字
    LeaderboardView, // 查看排行榜
}

/// 排行榜类型
pub enum LeaderboardType {
    Moves,
    Time,
}

pub struct Game {
    state: GameState,
    difficulty: Difficulty,
    cards: Vec<Card>,
    images: HashMap<usize, Image>,
    back_image: Image,
    background_game: Option<Image>,  // ← 游戏界面背景图
    background_leaderboard: Option<Image>,  // ← 排行榜界面背景图
    background_menu: Option<Image>,  // ← 菜单界面背景图（缓存，只加载一次）
    first_pick: Option<usize>,
    second_pick: Option<usize>,
    wait_timer: f32,
    matched: usize,
    moves: usize,
    message: String,
    
    // 计时相关
    start_time: Option<Instant>,
    elapsed: f32,
    
    // 排行榜相关
    leaderboard: Leaderboard,
    input_buffer: String,
    leaderboard_type: LeaderboardType,
    leaderboard_view_only: bool,
    bgm: Option<BgmPlayer>,
}

impl Game {
    pub fn new(ctx: &mut Context) -> GameResult<Self> {
        println!("[GAME] 游戏初始化开始");
        let back_image = load_back_image(ctx)?;
        println!("[GAME] 卡牌背景图加载完成");

        // ✅ 加载游戏界面的背景图（只用于翻牌界面）
        let background_game = load_background_image(ctx);
        if background_game.is_some() {
            println!("[GAME] ✅ 游戏背景图加载成功");
        } else {
            println!("[GAME] ⚠️ 使用默认背景");
        }

        // ✅ 加载排行榜界面的背景图（缓存，只加载一次）
        let background_leaderboard = load_leaderboard_background(ctx);
        if background_leaderboard.is_some() {
            println!("[GAME] ✅ 排行榜背景图加载成功");
        } else {
            println!("[GAME] ⚠️ 排行榜背景图加载失败，使用默认背景");
        }

        // ✅ 加载菜单界面的背景图（缓存，只加载一次）
        let background_menu = load_menu_background(ctx);
        if background_menu.is_some() {
            println!("[GAME] ✅ 菜单背景图加载成功");
        } else {
            println!("[GAME] ⚠️ 菜单背景图加载失败，使用默认背景");
        }

        // 加载背景音乐
        println!("[GAME] 准备加载BGM");
        let bgm = match crate::audio::BgmPlayer::new() {
            Ok(player) => {
                println!("[GAME] ✅ BGM加载完毕，自动循环播放");
                Some(player)
            }
            Err(e) => {
                eprintln!("[WARN] 背景音乐加载失败: {}", e);
                None
            }
        };

        Ok(Game {
            state: GameState::Menu,
            difficulty: Difficulty::Easy,
            cards: Vec::new(),
            images: HashMap::new(),
            back_image,
            background_game,  // ← 存储游戏背景图
            background_leaderboard,  // ← 存储排行榜背景图
            background_menu,  // ← 存储菜单背景图
            first_pick: None,
            second_pick: None,
            wait_timer: 0.0,
            matched: 0,
            moves: 0,
            message: "".to_string(),
            start_time: None,
            elapsed: 0.0,
            leaderboard: Leaderboard::load(),
            input_buffer: String::new(),
            leaderboard_type: LeaderboardType::Moves,
            leaderboard_view_only: false,
            bgm,
        })
    }
    pub fn start_game(&mut self, ctx: &mut Context, diff: Difficulty) -> GameResult {
        use rand::seq::SliceRandom;

        self.difficulty = diff;
        let pair_count = diff.pair_count();

        // 加载对应数量的牌面图片
        self.images = load_card_images(ctx, pair_count)?;

        // 生成配对牌组（每张出现两次）
        let mut ids: Vec<usize> = (0..pair_count).chain(0..pair_count).collect();
        ids.shuffle(&mut rand::thread_rng());
        self.cards = ids.into_iter()
            .map(|id| Card { pair_id: id, state: CardState::Hidden })
            .collect();

        // 重置状态
        self.first_pick = None;
        self.second_pick = None;
        self.wait_timer = 0.0;
        self.matched = 0;
        self.moves = 0;
        self.message = "Pick a card".to_string();
        self.state = GameState::Playing;

        // 开始计时
        self.start_time = Some(Instant::now());
        self.elapsed = 0.0;

        Ok(())
    }
   fn toggle_pause(&mut self) {  // ← 注意：已经是 &mut self
    match self.state {
        GameState::Playing => {
            // 暂停时保存当前时间 + 暂停音乐
            if let Some(start) = self.start_time {
                self.elapsed = start.elapsed().as_secs_f32();
            }
            // ✅ 修复：使用 &mut 引用
            if let Some(bgm) = &mut self.bgm {
                bgm.pause();
            }
            self.state = GameState::Paused;
        }
        GameState::Paused => {
            // 恢复时调整开始时间，使其包含暂停前的已流逝时间
            // 这样 start.elapsed() 就能正确计算总游戏时间
            let now = Instant::now();
            let adjusted_start = now - std::time::Duration::from_secs_f32(self.elapsed);
            self.start_time = Some(adjusted_start);
            // ✅ 修复：使用 &mut 引用
            if let Some(bgm) = &mut self.bgm {
                bgm.resume();
            }
            self.state = GameState::Playing;
        }
        _ => {}
    }
}
   fn card_position(&self, ctx: &mut Context, index: usize) -> (f32, f32) {
    let (w, _h) = ctx.gfx.drawable_size();
    let cols = self.difficulty.cols();
    let col = index % cols;
    let row = index / cols;

    let total_w = cols as f32 * CARD_W + (cols - 1) as f32 * GAP;
    let start_x = (w - total_w) / 2.0;
    let start_y = 100.0;

    let x = start_x + col as f32 * (CARD_W + GAP);
    let y = start_y + row as f32 * (CARD_H + GAP);
    (x, y)
}

    fn card_at(&self, ctx: &mut Context, mx: f32, my: f32) -> Option<usize> {
        for i in 0..self.cards.len() {
            let (x, y) = self.card_position(ctx, i);
            if mx >= x && mx < x + CARD_W && my >= y && my < y + CARD_H {
                return Some(i);
            }
        }
        None
    }

    fn click(&mut self, index: usize) {
        if self.wait_timer > 0.0 { return; }
        if self.first_pick.is_some() && self.second_pick.is_some() { return; }
        if !matches!(self.cards[index].state, CardState::Hidden) { return; }

        self.cards[index].state = CardState::Flipping(0.0);

        if self.first_pick.is_none() {
            self.first_pick = Some(index);
            self.message = "Pick second card".to_string();
        } else {
            self.second_pick = Some(index);
            self.moves += 1;

            let a = self.first_pick.unwrap();
            let b = index;

            if self.cards[a].pair_id == self.cards[b].pair_id {
                self.message = "Match!".to_string();
            } else {
                self.message = "No match, flipping back".to_string();
                self.wait_timer = MISMATCH_WAIT;
            }
        }
    }

    fn update_animations(&mut self, dt: f32) {
        for card in &mut self.cards {
            card.state = match card.state {
                CardState::Flipping(t) => {
                    let nt = t + dt / FLIP_TIME;
                    if nt >= 1.0 { CardState::Shown } else { CardState::Flipping(nt) }
                }
                CardState::Unflipping(t) => {
                    let nt = t + dt / FLIP_TIME;
                    if nt >= 1.0 { CardState::Hidden } else { CardState::Unflipping(nt) }
                }
                other => other,
            };
        }

        if self.wait_timer > 0.0 {
            self.wait_timer -= dt;
            if self.wait_timer <= 0.0 {
                if let (Some(a), Some(b)) = (self.first_pick, self.second_pick) {
                    if self.cards[a].pair_id != self.cards[b].pair_id {
                        self.cards[a].state = CardState::Unflipping(0.0);
                        self.cards[b].state = CardState::Unflipping(0.0);
                    }
                }
                self.first_pick = None;
                self.second_pick = None;
            }
        }

        if let (Some(a), Some(b)) = (self.first_pick, self.second_pick) {
            if self.cards[a].pair_id == self.cards[b].pair_id
                && matches!(self.cards[a].state, CardState::Shown)
                && matches!(self.cards[b].state, CardState::Shown)
            {
                self.cards[a].state = CardState::Matched;
                self.cards[b].state = CardState::Matched;
                self.matched += 1;
                self.first_pick = None;
                self.second_pick = None;

                if self.matched == self.difficulty.pair_count() {
                    // 停止计时
                    if let Some(start) = self.start_time {
                        self.elapsed = start.elapsed().as_secs_f32();
                    }
                    self.start_time = None;

                    // 检查是否入榜
                    if self.leaderboard.is_top5(self.difficulty, self.moves, self.elapsed) {
                        self.message = format!("New record! Moves: {}, Time: {:.1}s", self.moves, self.elapsed);
                        self.input_buffer.clear();
                        self.state = GameState::NameInput;
                    } else {
                        self.message = format!("Win! Moves: {}, Time: {:.1}s", self.moves, self.elapsed);
                        self.state = GameState::Win;
                    }
                } else {
                    self.message = "Continue".to_string();
                }
            }
        }
    }

    fn format_time(secs: f32) -> String {
        let mins = (secs / 60.0) as usize;
        let secs = (secs % 60.0) as usize;
        if mins > 0 {
            format!("{}m {}s", mins, secs)
        } else {
            format!("{}s", secs)
        }
    }

 fn draw_card(&self, ctx: &mut Context, canvas: &mut Canvas, card: &Card, x: f32, y: f32) -> GameResult {
        let (scale_x, showing_front) = match card.state {
            CardState::Hidden => (1.0, false),
            CardState::Flipping(t) => ((1.0 - 2.0 * t).abs(), t > 0.5),
            CardState::Unflipping(t) => ((1.0 - 2.0 * t).abs(), t < 0.5),
            CardState::Shown | CardState::Matched => (1.0, true),
        };

        let cx = x + CARD_W / 2.0;
        let cy = y + CARD_H / 2.0;
        let alpha = if matches!(card.state, CardState::Matched) { 0.25 } else { 1.0 };

        if showing_front {
            if let Some(img) = self.images.get(&card.pair_id) {
                let sx = CARD_W / img.width() as f32;
                let sy = CARD_H / img.height() as f32;
                canvas.draw(img, DrawParam::new()
                    .dest([cx, cy])
                    .offset([0.5, 0.5])
                    .scale([sx * scale_x, sy])
                    .color(Color::new(1.0, 1.0, 1.0, alpha)));
            } else {
                let rect = Mesh::new_rectangle(ctx, DrawMode::fill(),
                    Rect::new(-CARD_W / 2.0, -CARD_H / 2.0, CARD_W, CARD_H),
                    Color::new(0.8, 0.2, 0.2, alpha))?;
                canvas.draw(&rect, DrawParam::new().dest([cx, cy]).scale([scale_x, 1.0]));
            }
        } else {
            let bw = self.back_image.width() as f32;
            let bh = self.back_image.height() as f32;
            if bw > 0.0 && bh > 0.0 {
                let sx = CARD_W / bw;
                let sy = CARD_H / bh;
                canvas.draw(&self.back_image, DrawParam::new()
                    .dest([cx, cy])
                    .offset([0.5, 0.5])
                    .scale([sx * scale_x, sy]));
            } else {
                let rect = Mesh::new_rectangle(ctx, DrawMode::fill(),
                    Rect::new(-CARD_W / 2.0, -CARD_H / 2.0, CARD_W, CARD_H),
                    Color::from_rgb(60, 80, 120))?;
                canvas.draw(&rect, DrawParam::new().dest([cx, cy]).scale([scale_x, 1.0]));
            }
        }
        Ok(())
    }
fn draw_game(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
    let (w, h) = ctx.gfx.drawable_size();
    const BASE_W: f32 = 1024.0;
    let scale = w / BASE_W;
    
    // 绘制背景图
    if let Some(bg) = &self.background_game {
        let scale_x = w / bg.width() as f32;
        let scale_y = h / bg.height() as f32;
        canvas.draw(
            bg,
            DrawParam::new()
                .dest([w / 2.0, h / 2.0])
                .offset([0.5, 0.5])
                .scale([scale_x, scale_y])
        );
    } else {
        let bg_rect = Mesh::new_rectangle(
            ctx,
            DrawMode::fill(),
            Rect::new(0.0, 0.0, w, h),
            Color::from_rgb(30, 30, 40)
        )?;
        canvas.draw(&bg_rect, DrawParam::new());
    }
    
    // 绘制卡牌
    for (i, card) in self.cards.iter().enumerate() {
        let (x, y) = self.card_position(ctx, i);
        self.draw_card(ctx, canvas, card, x, y)?;
    }

    // 顶部信息文字（黑色，带缩放）
    let info = Text::new(format!(
        "Moves: {}  Matches: {}/{}  Time: {}",
        self.moves, self.matched, self.difficulty.pair_count(), Self::format_time(self.elapsed)
    ));
    canvas.draw(&info, DrawParam::new()
        .dest([20.0 * scale, 20.0 * scale])
        .scale([scale, scale])
        .color(Color::BLACK));

    // 提示消息（黑色，带缩放）
    let msg = Text::new(self.message.as_str());
    canvas.draw(&msg, DrawParam::new()
        .dest([20.0 * scale, 60.0 * scale])
        .scale([scale, scale])
        .color(Color::BLACK));

    // 暂停和退出按钮（带缩放）
    let btn_w = 80.0 * scale;
    let btn_h = 30.0 * scale;
    let btn_offset = 20.0 * scale;
    let gap_10 = 10.0 * scale;

    // 暂停按钮（右上角）
    let pause_x = w - btn_w - btn_offset;
    let pause_y = btn_offset;
    let pause_rect = Mesh::new_rectangle(ctx, DrawMode::fill(),
        Rect::new(0.0, 0.0, btn_w, btn_h), Color::from_rgba(167,236,240,200))?;
    canvas.draw(&pause_rect, DrawParam::new().dest([pause_x, pause_y]));
    let pause_text = Text::new("Pause");
    let pause_text_size = pause_text.measure(ctx)?;
    let pause_text_w = pause_text_size.x * scale;
    let pause_text_h = pause_text_size.y * scale;
    canvas.draw(&pause_text, DrawParam::new()
        .dest([pause_x + (btn_w - pause_text_w) / 2.0, pause_y + (btn_h - pause_text_h) / 2.0])
        .scale([scale, scale])
        .color(Color::BLACK));

    // 退出按钮（暂停按钮下方）
    let exit_y = pause_y + btn_h + gap_10;
    let exit_rect = Mesh::new_rectangle(ctx, DrawMode::fill(),
        Rect::new(0.0, 0.0, btn_w, btn_h), Color::from_rgba(240,175,167,200))?;
    canvas.draw(&exit_rect, DrawParam::new().dest([pause_x, exit_y]));
    let exit_text = Text::new("Exit");
    let exit_text_size = exit_text.measure(ctx)?;
    let exit_text_w = exit_text_size.x * scale;
    let exit_text_h = exit_text_size.y * scale;
    canvas.draw(&exit_text, DrawParam::new()
        .dest([pause_x + (btn_w - exit_text_w) / 2.0, exit_y + (btn_h - exit_text_h) / 2.0])
        .scale([scale, scale])
        .color(Color::BLACK));

    Ok(())
}
    fn draw_paused(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        // 先绘制游戏画面
        self.draw_game(ctx, canvas)?;

        let (w, h) = ctx.gfx.drawable_size();

        // 半透明遮罩
        let overlay = Mesh::new_rectangle(ctx, DrawMode::fill(),
            Rect::new(0.0, 0.0, w, h),
            Color::new(0.0, 0.0, 0.0, 0.5))?;
        canvas.draw(&overlay, DrawParam::new());

        // 白色半透明遮罩（位于屏幕中央，占据1/2高度1/2宽度）
        let white_overlay_w = w / 2.0;
        let white_overlay_h = h / 2.0;
        let white_overlay_x = (w - white_overlay_w) / 2.0;
        let white_overlay_y = (h - white_overlay_h) / 2.0;
        let white_overlay = Mesh::new_rectangle(ctx, DrawMode::fill(),
            Rect::new(0.0, 0.0, white_overlay_w, white_overlay_h),
            Color::new(1.0, 1.0, 1.0, 0.5))?;
        canvas.draw(&white_overlay, DrawParam::new().dest([white_overlay_x, white_overlay_y]));

        // 暂停文字（使用宽度计算实现精确居中）
        let pause_text = Text::new("Paused");
        let pause_text_width = pause_text.measure(ctx)?.x * 3.0;
        canvas.draw(&pause_text, DrawParam::new()
            .dest([(w - pause_text_width) / 2.0, h / 2.0 - 30.0])
            .scale([3.0, 3.0])
            .color(Color::BLACK));

        // 继续提示（使用宽度计算实现精确居中）
        let hint = Text::new("Click anywhere to continue");
        let hint_width = hint.measure(ctx)?.x;
        canvas.draw(&hint, DrawParam::new()
            .dest([(w - hint_width) / 2.0, h / 2.0 + 60.0])
            .color(Color::from_rgb(143,124,95)));

        Ok(())
    }

    fn draw_win(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
        let (win_w, win_h) = ctx.gfx.drawable_size();
        const BASE_W: f32 = 1024.0;
        let scale = win_w / BASE_W;

        let (w, h) = ctx.gfx.drawable_size();
        self.draw_game(ctx, canvas)?;

        // 胜利遮罩
        let overlay = Mesh::new_rectangle(ctx, DrawMode::fill(),
            Rect::new(0.0, 0.0, w, h),
            Color::new(0.0, 0.0, 0.0, 0.5))?;
        canvas.draw(&overlay, DrawParam::new());

        // 胜利文字：缩放叠加窗口scale，坐标偏移乘scale
        let win_text = Text::new(format!("Victory!\nMoves: {}\nTime: {}\nDifficulty: {}", 
            self.moves, Self::format_time(self.elapsed), self.difficulty.name()));
        canvas.draw(&win_text, DrawParam::new()
            .dest([w / 2.0-100.0, h / 2.0 - 60.0 * scale])
            .offset([0.5, 0.5])
            .scale([2.0 * scale, 2.0 * scale])
            .color( Color::from_rgb( 20 ,40 , 60 ) ));

        // 重玩按钮尺寸全部乘缩放
        let btn_w = 180.0 * scale;
        let btn_h = 50.0 * scale;
        let btn_gap = 20.0 * scale;
        let total_btn_w = btn_w * 2.0 + btn_gap;
        let btn_start_x = (w - total_btn_w) / 2.0;
        let btn_y = h / 2.0 + 80.0 * scale;

        // Play Again 按钮
        let replay_x = btn_start_x;
        let replay_rect = Mesh::new_rectangle(ctx, DrawMode::fill(),
            Rect::new(0.0, 0.0, btn_w, btn_h),
            Color::from_rgba(167,236,240,200))?;
        canvas.draw(&replay_rect, DrawParam::new().dest([replay_x, btn_y]));
        let play_text = Text::new("Play Again");
        let play_text_size = play_text.measure(ctx)?;
        let play_text_w = play_text_size.x * scale;
        let play_text_h = play_text_size.y * scale;
        canvas.draw(&play_text, DrawParam::new()
            .dest([replay_x + (btn_w - play_text_w) / 2.0, btn_y + (btn_h - play_text_h) / 2.0])
            .scale([scale, scale])
            .color(Color::BLACK));

        // Back to Menu 按钮
        let menu_x = btn_start_x + btn_w + btn_gap;
        let menu_rect = Mesh::new_rectangle(ctx, DrawMode::fill(),
            Rect::new(0.0, 0.0, btn_w, btn_h),
            Color::from_rgba(240,175,167,200))?;
        canvas.draw(&menu_rect, DrawParam::new().dest([menu_x, btn_y]));
        let menu_text = Text::new("Back to Menu");
        let menu_text_size = menu_text.measure(ctx)?;
        let menu_text_w = menu_text_size.x * scale;
        let menu_text_h = menu_text_size.y * scale;
        canvas.draw(&menu_text, DrawParam::new()
            .dest([menu_x + (btn_w - menu_text_w) / 2.0, btn_y + (btn_h - menu_text_h) / 2.0])
            .scale([scale, scale])
            .color(Color::BLACK));

        Ok(())
    }

    fn draw_name_input(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
    let (win_w, win_h) = ctx.gfx.drawable_size();
    const BASE_W: f32 = 1024.0;
    let scale = win_w / BASE_W;

    let (w, h) = ctx.gfx.drawable_size();
    self.draw_game(ctx, canvas)?;

    // 遮罩
    let overlay = Mesh::new_rectangle(ctx, DrawMode::fill(),
        Rect::new(0.0, 0.0, w, h),
        Color::new(0.0, 0.0, 0.0, 0.7))?;
    canvas.draw(&overlay, DrawParam::new());

    // 标题（使用宽度计算实现精确居中）
    let title = Text::new("New Record!");
    let title_width = title.measure(ctx)?.x * 2.5 * scale;
    canvas.draw(&title, DrawParam::new()
        .dest([(w - title_width) / 2.0, h * 0.25])
        .scale([2.5 * scale, 2.5 * scale])
        .color(Color::YELLOW));

    // 成绩显示（使用宽度计算实现精确居中）
    let stats = Text::new(format!("Moves: {}\nTime: {}", self.moves, Self::format_time(self.elapsed)));
    let stats_width = stats.measure(ctx)?.x * 1.5 * scale;
    canvas.draw(&stats, DrawParam::new()
        .dest([(w - stats_width) / 2.0, h * 0.35])
        .scale([1.5 * scale, 1.5 * scale])
        .color(Color::WHITE));

    // 输入框背景（尺寸随窗口缩放）
    let input_box_w = 400.0 * scale;
    let input_box_h = 50.0 * scale;
    let input_bg = Mesh::new_rectangle(ctx, DrawMode::fill(),
        Rect::new(0.0, 0.0, input_box_w, input_box_h),
        Color::from_rgb(60, 60, 80))?;
    canvas.draw(&input_bg, DrawParam::new()
        .dest([(w - input_box_w) / 2.0, h * 0.45]));

    // 输入文字
    let input_text = Text::new(format!("{}|", self.input_buffer));
    canvas.draw(&input_text, DrawParam::new()
        .dest([(w - input_box_w) / 2.0 + 20.0 * scale, h * 0.45 + 5.0 * scale])
        .scale([1.2 * scale, 1.2 * scale])
        .color(Color::WHITE));

    // 提示文字（使用宽度计算实现精确居中）
    let hint = Text::new("Enter your name (max 16 chars)\nPress Enter to confirm");
    let hint_width = hint.measure(ctx)?.x * scale;
    canvas.draw(&hint, DrawParam::new()
        .dest([(w - hint_width) / 2.0, h * 0.55])
        .scale([scale, scale])
        .color(Color::from_rgb(128, 128, 128)));

    Ok(())
}

    fn draw_leaderboard(&self, ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
    let (win_w, win_h) = ctx.gfx.drawable_size();
    const BASE_W: f32 = 1024.0;
    let scale = win_w / BASE_W;
    let (w, h) = ctx.gfx.drawable_size();

    // ✅ 绘制排行榜背景图（仿照菜单背景图逻辑）
    if let Some(bg) = &self.background_leaderboard {
        let scale_x = w / bg.width() as f32;
        let scale_y = h / bg.height() as f32;
        canvas.draw(
            bg,
            DrawParam::new()
                .dest([w / 2.0, h / 2.0])
                .offset([0.5, 0.5])
                .scale([scale_x, scale_y])
        );
    }

    // 标题（使用宽度计算实现精确居中，深色背景改为深色）
    let title = Text::new("Ranking");
    let title_width = title.measure(ctx)?.x * 2.0 * scale;
    canvas.draw(&title, DrawParam::new()
        .dest([(w - title_width) / 2.0, 50.0 * scale])
        .scale([2.0 * scale, 2.0 * scale])
        .color( Color :: WHITE ));

    // 当前榜单信息文本（如 "Easy - By Moves"）
    let type_name = match self.leaderboard_type {
        LeaderboardType::Moves => "By Moves",
        LeaderboardType::Time => "By Time",
    };
    let subtitle = Text::new(format!("{} - {}", self.difficulty.name(), type_name));
    let subtitle_width = subtitle.measure(ctx)?.x * 1.3 * scale;
    let subtitle_y = 100.0 * scale;
    canvas.draw(&subtitle, DrawParam::new()
        .dest([(w - subtitle_width) / 2.0, subtitle_y])
        .scale([1.3 * scale, 1.3 * scale])
        .color( self . difficulty .color ()));

    // view-only模式下不绘制切换按钮，表格位置上移
    let row_start_y = if self.leaderboard_view_only {
        subtitle_y + 40.0 * scale
    } else {
        // 难度选择按钮
        let diff_btn_w = 100.0 * scale;
        let diff_btn_h = 40.0 * scale;
        let diff_btn_gap = 20.0 * scale;
        let total_diff_w = diff_btn_w * 3.0 + diff_btn_gap * 2.0;
        let diff_start_x = (w - total_diff_w) / 2.0;
        let diff_y = subtitle_y + 30.0 * scale;

        for (i, &diff) in crate::difficulty::DIFFICULTIES.iter().enumerate() {
            let x = diff_start_x + i as f32 * (diff_btn_w + diff_btn_gap);
            let is_selected = self.difficulty == diff;

            let bg_color = if is_selected {
                diff.color()
            } else {
                Color::from_rgb(70, 70, 80)
            };
            let rect = Mesh::new_rectangle(ctx, DrawMode::fill(),
                Rect::new(0.0, 0.0, diff_btn_w, diff_btn_h), bg_color)?;
            canvas.draw(&rect, DrawParam::new().dest([x, diff_y]));

            let label = Text::new(diff.name());
            let label_size = label.measure(ctx)?;
            let label_w = label_size.x * scale;
            let label_h = label_size.y * scale;
            canvas.draw(&label, DrawParam::new()
                .dest([x + (diff_btn_w - label_w) / 2.0, diff_y + (diff_btn_h - label_h) / 2.0])
                .scale([scale, scale])
                .color( if is_selected {Color :: BLACK }else {Color :: WHITE }));
        }

        // 步数榜/时间榜切换按钮
        let type_btn_w = 120.0 * scale;
        let type_btn_h = 35.0 * scale;
        let type_btn_gap = 20.0 * scale;
        let total_type_w = type_btn_w * 2.0 + type_btn_gap;
        let type_start_x = (w - total_type_w) / 2.0;
        let type_y = diff_y + diff_btn_h + 15.0 * scale;
        let diff_color = self.difficulty.color();

        // 步数榜按钮（选中时使用难度颜色）
        let moves_x = type_start_x;
        let moves_selected = matches!(self.leaderboard_type, LeaderboardType::Moves);
        let moves_bg = if moves_selected {
            diff_color
        } else {
            Color::from_rgb(70,70, 80)  // 未选中时使用浅灰色背景
        };
        let moves_rect = Mesh::new_rectangle(ctx, DrawMode::fill(),
            Rect::new(0.0, 0.0, type_btn_w, type_btn_h), moves_bg)?;
        canvas.draw(&moves_rect, DrawParam::new().dest([moves_x, type_y]));
        let moves_text = Text::new("By Moves");
        let moves_text_size = moves_text.measure(ctx)?;
        let moves_text_w = moves_text_size.x * scale;
        let moves_text_h = moves_text_size.y * scale;
        canvas.draw(&moves_text, DrawParam::new()
            .dest([moves_x + (type_btn_w - moves_text_w) / 2.0, type_y + (type_btn_h - moves_text_h) / 2.0])
            .scale([scale, scale])
            .color( if moves_selected {Color :: BLACK }else {Color :: WHITE }));

        // 时间榜按钮（选中时使用难度颜色）
        let time_x = type_start_x + type_btn_w + type_btn_gap;
        let time_selected = matches!(self.leaderboard_type, LeaderboardType::Time);
        let time_bg = if time_selected {
            diff_color
        } else {
            Color::from_rgb(70,70, 80)  // 未选中时使用浅灰色背景
        };
        let time_rect = Mesh::new_rectangle(ctx, DrawMode::fill(),
            Rect::new(0.0, 0.0, type_btn_w, type_btn_h), time_bg)?;
        canvas.draw(&time_rect, DrawParam::new().dest([time_x, type_y]));
        let time_text = Text::new("By Time");
        let time_text_size = time_text.measure(ctx)?;
        let time_text_w = time_text_size.x * scale;
        let time_text_h = time_text_size.y * scale;
        canvas.draw(&time_text, DrawParam::new()
            .dest([time_x + (type_btn_w - time_text_w) / 2.0, type_y + (type_btn_h - time_text_h) / 2.0])
            .scale([scale, scale])
            .color( if time_selected {Color :: BLACK }else {Color :: WHITE }));

        type_y + type_btn_h + 20.0 * scale
    };

    // 表格布局全部缩放
    let table_width = 400.0 * scale;
    let table_x = (w - table_width) / 2.0;
    let row_height = 35.0 * scale;

    // 列偏移全部乘scale
    let col_rank = table_x + 50.0 * scale;
    let col_name = table_x + 100.0 * scale;
    let col_moves = table_x + 270.0 * scale;
    let col_time = table_x + 330.0 * scale;


    

    // 表头文字加缩放
    canvas.draw(&Text::new("Rank"), DrawParam::new()
        .dest([col_rank, row_start_y])
        .scale([scale, scale])
        .color(Color::from_rgb(128, 128, 128)));
    canvas.draw(&Text::new("Name"), DrawParam::new()
        .dest([col_name, row_start_y])
        .scale([scale, scale])
        .color(Color::from_rgb(128, 128, 128)));
    canvas.draw(&Text::new("Moves"), DrawParam::new()
        .dest([col_moves, row_start_y])
        .scale([scale, scale])
        .color(Color::from_rgb(128, 128, 128)));
    canvas.draw(&Text::new("Time"), DrawParam::new()
        .dest([col_time, row_start_y])
        .scale([scale, scale])
        .color(Color::from_rgb(128, 128, 128)));

    // 获取对应类型的记录
    let records = match self.leaderboard_type {
        LeaderboardType::Moves => self.leaderboard.get_moves_records(self.difficulty),
        LeaderboardType::Time => self.leaderboard.get_time_records(self.difficulty),
    };

    for (i, record) in records.iter().enumerate() {
        let y = row_start_y + row_height + i as f32 * row_height;
        let rank_color = match i {
            0 => Color::from_rgb(255, 215, 0), 
            1 => Color::from_rgb(142, 142, 142), 
            2 => Color::from_rgb(205, 127, 50), 
            _ => Color::WHITE, 
        };

        // 排名
        canvas.draw(&Text::new(format!("{:>2}", i + 1)), DrawParam::new()
            .dest([col_rank, y])
            .scale([scale, scale])
            .color(rank_color));

        // 名字（截断到16个字符）
        let name_display = record.name.chars().take(16).collect::<String>();
        canvas.draw(&Text::new(name_display), DrawParam::new()
            .dest([col_name, y])
            .scale([scale, scale])
            .color(rank_color));

        // 步数
        canvas.draw(&Text::new(format!("{:>4}", record.moves)), DrawParam::new()
            .dest([col_moves, y])
            .scale([scale, scale])
            .color(rank_color));

        // 时间
        canvas.draw(&Text::new(Self::format_time(record.time_secs)), DrawParam::new()
            .dest([col_time, y])
            .scale([scale, scale])
            .color(rank_color));
    }

    if records.is_empty() {
        let no_records_text = Text::new("No records yet");
        let no_records_width = no_records_text.measure(ctx)?.x * scale;
        canvas.draw(&no_records_text, DrawParam::new()
            .dest([(w - no_records_width) / 2.0, row_start_y + row_height])
            .scale([scale, scale])
            .color(Color::from_rgb(128, 128, 128)));
    }

    // 返回菜单提示文字
    let return_hint = Text::new("Click anywhere to return to menu");
    let return_hint_width = return_hint.measure(ctx)?.x * scale;
    canvas.draw(&return_hint, DrawParam::new()
        .dest([(w - return_hint_width) / 2.0, h - 80.0 * scale])
        .scale([scale, scale])
        .color(Color::from_rgb(143,124,95)));

    Ok(())
}
}

impl EventHandler for Game {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32();

        if matches!(self.state, GameState::Playing) {
            self.update_animations(dt);

            // 更新计时
            if let Some(start) = self.start_time {
                self.elapsed = start.elapsed().as_secs_f32();
            }
        }

        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = Canvas::from_frame(ctx, Color::from_rgb(30, 30, 40));

        match self.state {
            GameState::Menu => crate::menu::draw_menu(ctx, &mut canvas, self.background_menu.as_ref())?,
            GameState::Playing => self.draw_game(ctx, &mut canvas)?,
            GameState::Paused => self.draw_paused(ctx, &mut canvas)?,
            GameState::Win => self.draw_win(ctx, &mut canvas)?,
            GameState::NameInput => self.draw_name_input(ctx, &mut canvas)?,
            GameState::LeaderboardView => {
                self.draw_leaderboard(ctx, &mut canvas)?;
            }
        }

        canvas.finish(ctx)?;
        Ok(())
    }

    fn mouse_button_down_event(&mut self, ctx: &mut Context, button: MouseButton, x: f32, y: f32) -> GameResult {
        if button != MouseButton::Left { return Ok(()); }

        match self.state {
            GameState::Menu => {
                let (w, h) = ctx.gfx.drawable_size();
                if let Some(action) = crate::menu::handle_menu_click(w, h, x, y) {
                    match action {
                        crate::menu::MenuAction::StartGame(diff) => {
                            self.start_game(ctx, diff)?;
                        }
                        crate::menu::MenuAction::ViewLeaderboard => {
                            self.leaderboard_view_only = false;
                            self.state = GameState::LeaderboardView;
                        }
                    }
                }
            }
            GameState::Playing => {
                let (w, _h) = ctx.gfx.drawable_size();
                const BASE_W: f32 = 1024.0;
                let scale = w / BASE_W;
                let btn_w = 80.0 * scale;
                let btn_h = 30.0 * scale;
                let btn_offset = 20.0 * scale;
                let gap_10 = 10.0 * scale;

                let pause_x = w - btn_w - btn_offset;
                let pause_y = btn_offset;
                let exit_y = pause_y + btn_h + gap_10;

                // 检查暂停按钮
                if x >= pause_x && x < pause_x + btn_w && y >= pause_y && y < pause_y + btn_h {
                    self.toggle_pause();
                    return Ok(());
                }

                // 检查退出按钮
                if x >= pause_x && x < pause_x + btn_w && y >= exit_y && y < exit_y + btn_h {
                    self.state = GameState::Menu;
                    return Ok(());
                }

                // 检查卡牌点击
                if let Some(idx) = self.card_at(ctx, x, y) {
                    self.click(idx);
                }
            }
            GameState::Paused => {
                // 点击任意位置恢复游戏
                self.toggle_pause();
            }
            GameState::Win => {
                let (w, h) = ctx.gfx.drawable_size();
                let btn_w = 180.0;
                let btn_h = 50.0;
                let btn_gap = 20.0;
                let total_btn_w = btn_w * 2.0 + btn_gap;
                let btn_start_x = (w - total_btn_w) / 2.0;
                let btn_y = h / 2.0 + 80.0;

                // Play Again 按钮：重玩同难度
                let replay_x = btn_start_x;
                if x >= replay_x && x < replay_x + btn_w && y >= btn_y && y < btn_y + btn_h {
                    self.start_game(ctx, self.difficulty)?;
                    return Ok(());
                }

                // Back to Menu 按钮：返回主菜单
                let menu_x = btn_start_x + btn_w + btn_gap;
                if x >= menu_x && x < menu_x + btn_w && y >= btn_y && y < btn_y + btn_h {
                    self.state = GameState::Menu;
                    return Ok(());
                }
            }
            GameState::LeaderboardView => {
                // view-only模式下点击任意位置返回菜单
                if self.leaderboard_view_only {
                    self.leaderboard_view_only = false;
                    self.state = GameState::Menu;
                    return Ok(());
                }

                let (w, _h) = ctx.gfx.drawable_size();
                const BASE_W: f32 = 1024.0;
                let scale = w / BASE_W;

                // 检查难度按钮点击（与绘制逻辑保持一致）
                let diff_btn_w = 100.0 * scale;
                let diff_btn_h = 40.0 * scale;
                let diff_btn_gap = 20.0 * scale;
                let total_diff_w = diff_btn_w * 3.0 + diff_btn_gap * 2.0;
                let diff_start_x = (w - total_diff_w) / 2.0;
                let subtitle_y = 100.0 * scale;
                let diff_y = subtitle_y + 30.0 * scale;

                for (i, &diff) in crate::difficulty::DIFFICULTIES.iter().enumerate() {
                    let btn_x = diff_start_x + i as f32 * (diff_btn_w + diff_btn_gap);
                    if x >= btn_x && x < btn_x + diff_btn_w && y >= diff_y && y < diff_y + diff_btn_h {
                        self.difficulty = diff;
                        return Ok(());
                    }
                }

                // 检查类型按钮点击（与绘制逻辑保持一致）
                let type_btn_w = 120.0 * scale;
                let type_btn_h = 35.0 * scale;
                let type_btn_gap = 20.0 * scale;
                let total_type_w = type_btn_w * 2.0 + type_btn_gap;
                let type_start_x = (w - total_type_w) / 2.0;
                let type_y = diff_y + diff_btn_h + 15.0 * scale;

                // 步数榜按钮
                if x >= type_start_x && x < type_start_x + type_btn_w && y >= type_y && y < type_y + type_btn_h {
                    self.leaderboard_type = LeaderboardType::Moves;
                    return Ok(());
                }

                // 时间榜按钮
                let time_x = type_start_x + type_btn_w + type_btn_gap;
                if x >= time_x && x < time_x + type_btn_w && y >= type_y && y < type_y + type_btn_h {
                    self.leaderboard_type = LeaderboardType::Time;
                    return Ok(());
                }

                // 点击其他位置返回菜单
                self.state = GameState::Menu;
            }
            GameState::NameInput => {
                // 名字输入界面只响应键盘
            }
        }

        Ok(())
    }

    fn text_input_event(&mut self, _ctx: &mut Context, character: char) -> GameResult {
        if matches!(self.state, GameState::NameInput) {
            // 过滤控制字符（如Backspace产生的\u{8}）
            if character.is_ascii_graphic() || character == ' ' {
                if self.input_buffer.len() < 16 {
                    self.input_buffer.push(character);
                }
            }
        }
        Ok(())
    }

    fn key_down_event(&mut self, _ctx: &mut Context, input: KeyInput, _repeat: bool) -> GameResult {
        if matches!(self.state, GameState::NameInput) {
            if let Some(keycode) = input.keycode {
                match keycode {
                    KeyCode::Back => {
                        self.input_buffer.pop();
                    }
                    KeyCode::Return => {
                        // 确认名字，保存记录
                        let name = if self.input_buffer.is_empty() {
                            "Player".to_string()
                        } else {
                            self.input_buffer.clone()
                        };

                        // 提交前判断能进入哪个榜
                        let (moves_ok, time_ok) = self.leaderboard.which_top5(self.difficulty, self.moves, self.elapsed);

                        self.leaderboard.add_record(self.difficulty, name.clone(), self.moves, self.elapsed);
                        self.leaderboard.save();

                        // 根据能进入的榜设置显示类型
                        self.leaderboard_type = match (moves_ok, time_ok) {
                            (false, true) => LeaderboardType::Time,
                            (true, false) => LeaderboardType::Moves,
                            (true, true) => {
                                // 两个榜都进了，选择排名更好的
                                let moves_rank = self.leaderboard.get_moves_records(self.difficulty)
                                    .iter().position(|r| r.moves == self.moves && (r.time_secs - self.elapsed).abs() < 0.01 && r.name == name);
                                let time_rank = self.leaderboard.get_time_records(self.difficulty)
                                    .iter().position(|r| r.moves == self.moves && (r.time_secs - self.elapsed).abs() < 0.01 && r.name == name);
                                match (moves_rank, time_rank) {
                                    (Some(m), Some(t)) => if m <= t { LeaderboardType::Moves } else { LeaderboardType::Time },
                                    (Some(_), None) => LeaderboardType::Moves,
                                    (None, Some(_)) => LeaderboardType::Time,
                                    (None, None) => LeaderboardType::Moves,
                                }
                            }
                            (false, false) => LeaderboardType::Moves,
                        };
                        self.leaderboard_view_only = true;
                        self.state = GameState::LeaderboardView;
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}