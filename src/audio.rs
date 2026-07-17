//! 背景音乐循环播放
use rodio::{Decoder, OutputStream, Sink};
use rodio::source::Source;
use std::fs::File;
use std::path::PathBuf;

pub const BGM_NAME: &str = "background_music.mp3";

pub struct BgmPlayer {
    _stream: OutputStream,
    sink: Sink,
}

impl BgmPlayer {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (stream, handle) = OutputStream::try_default()?;
        let sink = Sink::try_new(&handle)?;

        // 优先当前目录下 audio 文件夹
        let mut audio_path = PathBuf::from("audio");
        audio_path.push(BGM_NAME);

        // 当前目录没有音频文件就去上级目录查找
        if !audio_path.exists() {
            audio_path = PathBuf::from("../audio");
            audio_path.push(BGM_NAME);
        }

        println!("🔍 加载音频: {}", audio_path.display());

        let file = File::open(&audio_path)?;
        let audio_source = Decoder::new(file)?;
        let loop_audio = audio_source.repeat_infinite();

        sink.append(loop_audio);
        sink.set_volume(0.8);
        sink.play();

        println!("✅ 背景音乐加载完成，循环播放");
        Ok(Self { _stream: stream, sink })
    }

    pub fn play(&mut self) {
        self.sink.play();
        println!("▶️ 播放背景音乐");
    }

    pub fn pause(&mut self) {
        self.sink.pause();
        println!("⏸️ 暂停背景音乐");
    }

    pub fn resume(&mut self) {
        self.sink.play();
        println!("▶️ 恢复背景音乐");
    }
}