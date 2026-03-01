//! ระบบการเขียนสคริปต์ควบคุมและออบเจกต์ภายในเกม (Scripting Interface)
//!
//! ศูนย์กลางที่เชื่อมต่อและดึงเอาทุกระบบหลักของตัวเกม San Andreas
//! (เช่น ผู้เล่น, ยานพาหนะ, แก๊งโซน, ออบเจกต์) มารวมไว้เพื่อให้เรียกใช้งานง่าย

pub mod actors;
pub mod checkpoints;
pub mod classes;
pub mod core;
pub mod dialogs;
pub mod gangzones;
pub mod menus;
pub mod models;
pub mod npc;
pub mod objects;
pub mod pickups;
pub mod players;
pub mod textdraws;
pub mod textlabels;
pub mod vehicles;
