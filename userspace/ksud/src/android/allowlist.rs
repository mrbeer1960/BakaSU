//! `ksud allowlist-uids`：读取 `/data/adb/ksu/.allowlist`，输出已授权 uid。
//!
//! 文件格式（kernel/policy/allowlist.c）：
//!   u32 magic = 0x7f4b5355, u32 version = 4
//!   之后是 N 条 struct app_profile（每条 768 字节）：
//!     +0   version u32, +4 key[256], +260 curr_uid s32, +264 allow_su bool
use std::fs;

const KSU_ALLOWLIST: &str = "/data/adb/ksu/.allowlist";
const FILE_MAGIC: u32 = 0x7f4b_5355;
const FILE_FORMAT_VERSION: u32 = 4;
const RECORD_SIZE: usize = 768;
const UID_OFFSET: usize = 260;
const ALLOW_SU_OFFSET: usize = 264;

pub fn run_main() -> anyhow::Result<()> {
    let data = fs::read(KSU_ALLOWLIST)
        .map_err(|e| anyhow::anyhow!("read {KSU_ALLOWLIST} failed: {e}"))?;
    if data.len() < 8 {
        anyhow::bail!("allowlist file too short: {}", data.len());
    }
    let magic = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    let version = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    if magic != FILE_MAGIC {
        anyhow::bail!("invalid allowlist magic: {magic:#x}");
    }
    if version != FILE_FORMAT_VERSION {
        anyhow::bail!("unsupported allowlist version: {version}");
    }
    let mut uids: Vec<i32> = Vec::new();
    let mut off = 8usize;
    while off + RECORD_SIZE <= data.len() {
        let uid = i32::from_le_bytes([
            data[off + UID_OFFSET],
            data[off + UID_OFFSET + 1],
            data[off + UID_OFFSET + 2],
            data[off + UID_OFFSET + 3],
        ]);
        let allow = data[off + ALLOW_SU_OFFSET] != 0;
        if allow {
            uids.push(uid);
        }
        off += RECORD_SIZE;
    }
    uids.sort_unstable();
    uids.dedup();
    let joined = uids.iter().map(|u| u.to_string()).collect::<Vec<_>>().join(",");
    println!("{joined}");
    Ok(())
}
