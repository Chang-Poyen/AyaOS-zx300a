//! Render to the output that actually opened. Native 24-bit data remains
//! left-aligned i32 up to the last step. Only the metering copy is S16.
use crate::{output::Output, resample::Converter};

pub struct Pcm {
    source_rate: u32,
    source_bits: u32,
    channels: usize,
    converter: Option<Converter>,
    format: Option<(u32, u32)>,
    samples: Vec<i16>,
    packed: Vec<u8>,
    pub volume: u32,
}

impl Pcm {
    pub fn new(rate: u32, bits: u32, channels: u16) -> Self {
        Self {
            source_rate: rate,
            source_bits: bits,
            channels: channels as usize,
            converter: None,
            format: None,
            samples: Vec::with_capacity(16384),
            packed: Vec::new(),
            volume: 100,
        }
    }

    pub fn render(&mut self, input: &[i32], rate: u32, bits: u32) -> Result<(), String> {
        self.samples.clear();
        self.packed.clear();
        self.format = None;
        if self.channels == 0 || input.len() % self.channels != 0 {
            return Err("partial decoder frame".into());
        }
        if bits == 24 {
            if self.channels != 2 || self.source_rate != rate || self.source_bits != 24 {
                return Err("invalid native 24-bit stream".into());
            }
            self.converter = None;
            self.packed.reserve(input.len() * 3);
            self.samples.reserve(input.len());
            let gain = if self.volume == 0 {
                0.0
            } else if self.volume >= 100 {
                1.0
            } else {
                10f32.powf(-2.5 * (1.0 - self.volume as f32 / 100.0))
            };
            for &sample in input {
                let raw = sample >> 8;
                let v = if self.volume >= 100 {
                    raw
                } else {
                    ((raw as f32 * gain).round() as i32).clamp(-8_388_608, 8_388_607)
                };
                self.packed.extend_from_slice(&v.to_le_bytes()[..3]);
                self.samples.push((v >> 8) as i16);
            }
        } else if bits == 16 {
            if self.converter.as_ref().map(Converter::out_rate) != Some(rate) {
                self.converter = Some(Converter::new(
                    self.source_rate,
                    rate,
                    self.channels,
                    self.source_bits,
                ));
            }
            let converter = self.converter.as_mut().unwrap();
            converter.volume = self.volume;
            converter.push(input, &mut self.samples);
        } else {
            return Err("unsupported PCM format".into());
        }
        self.format = Some((rate, bits));
        Ok(())
    }

    pub fn send(&mut self, output: &mut Output, input: &[i32], retry: bool) -> Result<(), String> {
        // A retry on the same format reuses the buffer to avoid advancing
        // resampler history twice. A new format needs a fresh conversion.
        if !retry || self.format != Some((output.rate, output.bits)) {
            self.render(input, output.rate, output.bits)?;
        }
        match output.bits {
            24 => output.write_24(&self.packed, &self.samples),
            _ => output.write(&self.samples),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decode::{hint_from, Track};
    use std::io::Cursor;

    #[test]
    fn netease_real_flac_stereo_precision_and_fallback() {
        // Local 512-frame diagnostic ramps, generated with FFmpeg from the
        // integers below. No service, account or device is used.
        let fixtures: &[(u32, u32, &[u8])] = &[
            (
                96000,
                24,
                include_bytes!("../testdata/pcm-ramp-24-96000.flac"),
            ),
            (
                48000,
                24,
                include_bytes!("../testdata/pcm-ramp-24-48000.flac"),
            ),
            (
                44100,
                24,
                include_bytes!("../testdata/pcm-ramp-24-44100.flac"),
            ),
            (
                44100,
                16,
                include_bytes!("../testdata/pcm-ramp-16-44100.flac"),
            ),
        ];
        for &(rate, bits, data) in fixtures {
            let mut tr = Track::open_streaming(
                Box::new(Cursor::new(data.to_vec())),
                hint_from("audio/flac", "fixture.flac"),
                "audio/flac",
            )
            .unwrap();
            assert_eq!((tr.rate, tr.bits, tr.channels), (rate, bits, 2));
            assert!(tr.codec.eq_ignore_ascii_case("flac"));
            let mut block = vec![];
            let mut decoded = vec![];
            while tr.next(&mut block).unwrap().is_some() {
                decoded.extend_from_slice(&block);
            }
            assert_eq!(decoded.len(), 1024);
            let mut pcm = Pcm::new(rate, bits, 2);
            pcm.render(&decoded, rate, bits).unwrap();
            let source: Vec<i32> = (0..512)
                .flat_map(|i| [i * 257 - 64000, 73000 - i * 193])
                .collect();
            let expected: Vec<i16> = source.iter().map(|s| (*s >> 8) as i16).collect();
            assert_eq!(pcm.samples, expected);
            if bits == 24 {
                let raw: Vec<u8> = source
                    .iter()
                    .flat_map(|s| s.to_le_bytes()[..3].to_vec())
                    .collect();
                assert_eq!(pcm.packed, raw);
                pcm.render(&decoded, crate::resample::output_rate(rate), 16)
                    .unwrap();
                assert!(pcm.packed.is_empty());
                assert_eq!(pcm.samples.len(), if rate == 96000 { 514 } else { 1024 });
            }
        }
    }
    #[test]
    fn netease_packed_limits_volume_mute_and_bad_frames() {
        let mut pcm = Pcm::new(48000, 24, 2);
        let raw = [i32::MIN, 0x7fffff00, 0x100, -256];
        pcm.render(&raw, 48000, 24).unwrap();
        assert_eq!(
            pcm.packed,
            [0, 0, 128, 255, 255, 127, 1, 0, 0, 255, 255, 255]
        );
        pcm.volume = 50;
        pcm.render(&raw, 48000, 24).unwrap();
        assert!(pcm.samples[1] > 0 && pcm.samples[1] < 32767);
        pcm.volume = 0;
        pcm.render(&raw, 48000, 24).unwrap();
        assert_eq!(pcm.packed, [0; 12]);
        assert!(pcm.render(&raw, 96000, 24).is_err());
        assert!(pcm.render(&[100], 48000, 24).is_err());
    }
}
