//! NetEase quality choices and the format actually delivered to the decoder.
//! The v1 request format follows ZX300 Remix's cloud_quality.inc (MIT).
//! See THIRD-PARTY-NOTICES.md for the original attributions.
use super::api::{private_read, private_write, valid_id, Result};
use aes::cipher::{BlockEncrypt, KeyInit};
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fmt::Write;
use std::path::Path;

pub(super) const V1: &str = "/eapi/song/enhance/player/url/v1";

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Default,
    Exhigh,
    Lossless,
    #[default]
    Hires,
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preference {
    pub level: Level,
}

impl Preference {
    pub fn load(session: &Path) -> Self {
        private_read(&session.with_extension("quality"), 128)
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default()
    }
    pub fn edit(session: &Path, command: &str, arg: &str) -> Result<Value> {
        let mut p = Self::load(session);
        match command {
            "open" => (),
            "quality" => {
                p.level = match arg {
                    "default" => Level::Default,
                    "exhigh" => Level::Exhigh,
                    "lossless" => Level::Lossless,
                    "hires" => Level::Hires,
                    _ => return Err("未知的音質".into()),
                }
            }
            _ => return Err("未知的輸出選項".into()),
        }
        if command != "open" {
            let bytes = serde_json::to_vec(&p).map_err(|_| "音質設定錯誤")?;
            private_write(&session.with_extension("quality"), &bytes)
                .map_err(|_| "無法儲存音質設定")?;
        }
        Ok(json!({"quality":p.level}))
    }
}

// Only a validated song ID and an allowlisted tier go in this request.
// Authorization is provided separately by the user's existing HTTPS session.
#[derive(Serialize)]
struct Payload<'a> {
    ids: [u64; 1],
    level: Level,
    #[serde(rename = "encodeType")]
    encoding: &'a str,
    header: &'a str,
}

pub(super) fn request(id: &str, level: Level) -> Result<String> {
    if !valid_id(id) || level == Level::Default {
        return Err("無效的音質請求".into());
    }
    let body = Payload {
        ids: [id.parse().map_err(|_| "無效的歌曲編號")?],
        level,
        encoding: "flac",
        header: r#"{"os":"pc","appver":"","osver":"","deviceId":"pyncm!"}"#,
    };
    let data = serde_json::to_string(&body).map_err(|_| "音質請求格式錯誤")?;
    // Standard request serialization used by the upstream client, encrypt only.
    let path = "/api/song/enhance/player/url/v1";
    let checksum = Md5::digest(format!("nobody{path}use{data}md5forencrypt"));
    let mut input = format!("{path}-36cd479b6b5-{data}-36cd479b6b5-{checksum:x}").into_bytes();
    let pad = 16 - input.len() % 16;
    input.resize(input.len() + pad, pad as u8);
    let cipher = aes::Aes128::new(b"e82ckenh8dichen8".into());
    let mut form = String::with_capacity(7 + 2 * input.len());
    form.push_str("params=");
    for block in input.chunks_exact_mut(16) {
        cipher.encrypt_block((&mut *block).into());
        for byte in block {
            write!(&mut form, "{byte:02x}").unwrap();
        }
    }
    Ok(form)
}

// Copied only to the resolved item, never into the queued URL or account files.
#[derive(Debug, Copy, Clone)]
pub struct Source {
    pub preference: Preference,
    pub level: &'static str,
    pub bitrate: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playback {
    pub requested: Level,
    pub returned: &'static str,
    pub actual: &'static str,
    pub source_rate: u32,
    pub source_bits: u32,
    pub source_fallback: bool,
    pub output_fallback: bool,
    pub output_rate: u32,
    pub output_bits: u32,
}

impl Source {
    pub fn new(preference: Preference, track: &Value) -> Self {
        let level = match track["level"].as_str() {
            Some("standard") => "standard",
            Some("exhigh") => "exhigh",
            Some("lossless") => "lossless",
            Some("hires") => "hires",
            _ => "unknown",
        };
        let bitrate = track["br"]
            .as_u64()
            .filter(|v| *v > 0 && *v < 20_000_000)
            .unwrap_or(0) as u32;
        Self {
            preference,
            level,
            bitrate,
        }
    }

    // The decoder is authoritative. Never label MP3 as FLAC based on the requested tier.
    pub fn playback(
        &self,
        codec: &str,
        rate: u32,
        bits: u32,
        bytes: Option<u64>,
        duration: f64,
    ) -> Playback {
        let codec = codec.to_ascii_lowercase();
        let actual = if codec.contains("flac") {
            if self.level == "hires" && bits >= 24 && rate >= 48000 {
                "hires"
            } else {
                "lossless"
            }
        } else if codec.contains("mp3") || codec.contains("mpa") {
            let br = bytes
                .filter(|b| *b > 0 && duration > 1.0)
                .map(|b| (b as f64 * 8.0 / duration) as u32)
                .unwrap_or(self.bitrate);
            if (300_000..=345_000).contains(&br) {
                "exhigh"
            } else if (116_000..=140_000).contains(&br) {
                "standard"
            } else {
                "mp3"
            }
        } else {
            "unknown"
        };
        let flac = codec.contains("flac");
        let source_fallback = match self.preference.level {
            Level::Default => false,
            Level::Exhigh => {
                !flac && (actual == "standard" || (self.bitrate > 0 && self.bitrate < 300_000))
            }
            Level::Lossless => !flac,
            Level::Hires => !flac || bits < 24 || rate < 44100,
        };
        Playback {
            requested: self.preference.level,
            returned: self.level,
            actual,
            source_rate: rate,
            source_bits: if flac { bits } else { 0 },
            source_fallback,
            output_fallback: false,
            output_rate: 0,
            output_bits: 0,
        }
    }

    // The Sony bridge accepts packed 24-bit stereo. Leave other sources,
    // multichannel tracks and unsupported formats on Nextman's existing path.
    pub fn native_format(
        &self,
        codec: &str,
        rate: u32,
        bits: u32,
        channels: u16,
    ) -> Option<(u32, u32)> {
        if !codec.eq_ignore_ascii_case("flac")
            || channels != 2
            || !matches!(bits, 16 | 24)
            || !matches!(rate, 44100 | 48000 | 88200 | 96000 | 176400 | 192000)
            || (bits == 16 && rate <= 48000)
        {
            return None;
        }
        Some((rate, bits))
    }
}

impl Playback {
    pub fn opened(&mut self, rate: u32, bits: u32) {
        self.output_rate = rate;
        self.output_bits = bits;
        self.output_fallback =
            self.source_bits > 0 && (self.source_rate != rate || self.source_bits > bits);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_matches_upstream_c_for_three_tiers() {
        // Checksums of complete form bodies from Remix 8166383, using the
        // synthetic ID in its test_cloud_quality.py. No credentials or URLs.
        for (level, expected) in [
            (Level::Exhigh, "49e8324a8341ac66ffe4fcf39b41b286"),
            (Level::Lossless, "64a53ecb91f5f681c67cc53a2b23969f"),
            (Level::Hires, "040d5c70f7e120bae2595fc386fcac35"),
        ] {
            let form = request("123", level).unwrap();
            assert_eq!(format!("{:x}", Md5::digest(form)), expected);
        }
        assert!(request("123", Level::Default).is_err());
        assert!(request("123&br=1", Level::Hires).is_err());
    }

    #[test]
    fn decoded_audio_wins_over_service_claims() {
        let high = Source::new(Preference::default(), &json!({"level":"hires","br":320000}));
        let mp3 = high.playback("mp3", 44100, 16, Some(160000), 10.0);
        assert_eq!(mp3.actual, "standard");
        assert!(mp3.source_fallback);
        assert_eq!(high.native_format("mp3", 48000, 24, 2), None);
        assert_eq!(high.native_format("flac", 48000, 24, 6), None);
        assert_eq!(high.native_format("flac", 48000, 32, 2), None);
        assert_eq!(high.native_format("flac", 384000, 24, 2), None);
        assert_eq!(high.native_format("flac", 44100, 16, 2), None);
        assert_eq!(
            high.playback("flac", 44100, 16, None, 0.0).actual,
            "lossless"
        );
        assert_eq!(high.playback("mp3", 44100, 16, None, 0.0).actual, "exhigh");
        let low = Source::new(Preference::default(), &json!({"level":"lossless"}));
        assert_eq!(
            low.playback("flac", 96000, 24, None, 0.0).actual,
            "lossless"
        );
    }

    #[test]
    fn native_and_compatibility_are_distinct_even_at_the_same_rate() {
        let high = Source::new(Preference::default(), &json!({"level":"hires"}));
        for (rate, compat) in [
            (44100, 44100),
            (48000, 48000),
            (88200, 44100),
            (96000, 48000),
            (176400, 44100),
            (192000, 48000),
        ] {
            assert_eq!(high.native_format("flac", rate, 24, 2), Some((rate, 24)));
            let mut q = high.playback("flac", rate, 24, None, 0.0);
            q.opened(rate, 24);
            assert!(!q.output_fallback && !q.source_fallback);
            assert_eq!(crate::resample::output_rate(rate), compat);
            q.opened(compat, 16);
            assert!(q.output_fallback);
            let state = serde_json::to_value(&q).unwrap();
            assert_eq!(state["sourceBits"], 24);
            assert_eq!(state["outputBits"], 16);
            assert_eq!(state["outputRate"], compat);
            assert_eq!(state["outputFallback"], true);
        }
    }
}
