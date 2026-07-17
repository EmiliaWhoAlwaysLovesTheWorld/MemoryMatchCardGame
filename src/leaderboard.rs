// e:\NeedtobeEnglish\RustProjects\fromZQY\spider_solitaire\src\leaderboard.rs
//! 排行榜模块

use crate::difficulty::Difficulty;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const MAX_ENTRIES: usize = 5;
const FILE_NAME: &str = "leaderboard.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub name: String,
    pub moves: usize,
    pub time_secs: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Leaderboard {
    /// 步数榜：按步数升序排列（key格式："Easy_moves", "Medium_moves", "Hard_moves"）
    moves_records: HashMap<String, Vec<Record>>,
    /// 时间榜：按时间升序排列（key格式："Easy_time", "Medium_time", "Hard_time"）
    time_records: HashMap<String, Vec<Record>>,
}

impl Leaderboard {
    pub fn new() -> Self {
        Leaderboard {
            moves_records: HashMap::new(),
            time_records: HashMap::new(),
        }
    }

    fn get_key(diff: Difficulty, is_moves: bool) -> String {
        format!("{}_{}", diff.name(), if is_moves { "moves" } else { "time" })
    }

    pub fn load() -> Self {
        let manifest_dir = env!("CARGO_MANIFEST_DIR");
        let path = Path::new(manifest_dir).join(FILE_NAME);

        match fs::read_to_string(&path) {
            Ok(content) => match serde_json::from_str(&content) {
                Ok(lb) => lb,
                Err(_) => Leaderboard::new(),
            },
            Err(_) => Leaderboard::new(),
        }
    }

    pub fn save(&self) {
        let manifest_dir = env!("CARGO_MANIFEST_DIR");
        let path = Path::new(manifest_dir).join(FILE_NAME);

        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    /// 检查是否能进入步数榜或时间榜的前五名
    pub fn is_top5(&self, diff: Difficulty, moves: usize, time_secs: f32) -> bool {
        let (moves_ok, time_ok) = self.which_top5(diff, moves, time_secs);
        moves_ok || time_ok
    }

    /// 检查能进入哪些榜的前五名，返回 (能进步数榜, 能进时间榜)
    pub fn which_top5(&self, diff: Difficulty, moves: usize, time_secs: f32) -> (bool, bool) {
        let moves_key = Self::get_key(diff, true);
        let time_key = Self::get_key(diff, false);
        let empty = Vec::new();

        // 检查步数榜
        let moves_records = self.moves_records.get(&moves_key).unwrap_or(&empty);
        let moves_ok = moves_records.len() < MAX_ENTRIES || moves_records.iter().any(|r| moves < r.moves);

        // 检查时间榜
        let time_records = self.time_records.get(&time_key).unwrap_or(&empty);
        let time_ok = time_records.len() < MAX_ENTRIES || time_records.iter().any(|r| time_secs < r.time_secs);

        (moves_ok, time_ok)
    }

    /// 添加新记录到步数榜和时间榜
    pub fn add_record(&mut self, diff: Difficulty, name: String, moves: usize, time_secs: f32) {
        let moves_key = Self::get_key(diff, true);
        let time_key = Self::get_key(diff, false);

        let record = Record { name: name.clone(), moves, time_secs };

        // 添加到步数榜
        let moves_list = self.moves_records.entry(moves_key).or_insert_with(Vec::new);
        moves_list.push(record.clone());
        // 按步数升序，步数相同按时间升序
        moves_list.sort_by(|a, b| {
            a.moves.cmp(&b.moves).then_with(|| a.time_secs.partial_cmp(&b.time_secs).unwrap())
        });
        if moves_list.len() > MAX_ENTRIES {
            moves_list.truncate(MAX_ENTRIES);
        }

        // 添加到时间榜
        let time_list = self.time_records.entry(time_key).or_insert_with(Vec::new);
        time_list.push(record);
        // 按时间升序，时间相同按步数升序
        time_list.sort_by(|a, b| {
            a.time_secs.partial_cmp(&b.time_secs).unwrap().then_with(|| a.moves.cmp(&b.moves))
        });
        if time_list.len() > MAX_ENTRIES {
            time_list.truncate(MAX_ENTRIES);
        }
    }

    /// 获取步数榜
    pub fn get_moves_records(&self, diff: Difficulty) -> Vec<Record> {
        let key = Self::get_key(diff, true);
        self.moves_records.get(&key).cloned().unwrap_or_default()
    }

    /// 获取时间榜
    pub fn get_time_records(&self, diff: Difficulty) -> Vec<Record> {
        let key = Self::get_key(diff, false);
        self.time_records.get(&key).cloned().unwrap_or_default()
    }
}