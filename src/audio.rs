//! 背景音乐播放模块（rodio 0.17 兼容循环）
use rodio::{Decoder, OutputStream, Sink};
use rodio::source::Source;  // ← 重要！需要导入 Source trait
use std::fs::File;
use std::path::PathBuf;

pub const BGM_FILE: &str = "background_music.mp3";

pub struct BgmPlayer {
    _stream: OutputStream,
    sink: Sink,
}

impl BgmPlayer {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (stream, stream_handle) = OutputStream::try_default()?;
        let sink = Sink::try_new(&stream_handle)?;

        // 尝试多个路径
        let mut music_path = PathBuf::from("audio");
        music_path.push(BGM_FILE);
        
        if !music_path.exists() {
            // 尝试备用路径（你的项目有两层目录）
            music_path = PathBuf::from("new_card_game/audio");
            music_path.push(BGM_FILE);
        }
        
        if !music_path.exists() {
            // 尝试绝对路径
            music_path = PathBuf::from(r"C:\Users\15678\Desktop\rust\new_card_game\new_card_game\audio");
            music_path.push(BGM_FILE);
        }
        
        println!("🔍 加载音频: {}", music_path.display());
        
        let file = File::open(&music_path)?;
        let audio_source = Decoder::new(file)?;

        // 无限循环音频源（使用 repeat_infinite）
        let loop_source = audio_source.repeat_infinite();

        sink.append(loop_source);
        sink.set_volume(0.8);
        sink.play();

        println!("✅ 背景音乐加载成功，循环播放");
        Ok(Self {
            _stream: stream,
            sink,
        })
    }

    pub fn play(&mut self) {
        self.sink.play();
        println!("▶️ BGM播放");
    }

    pub fn pause(&mut self) {
        self.sink.pause();
        println!("⏸️ BGM暂停");
    }

    pub fn resume(&mut self) {
        self.sink.play();
        println!("▶️ BGM恢复");
    }
}