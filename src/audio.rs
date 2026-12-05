use crate::textures::{installed_java_client, java_object};
use macroquad::math::{Vec3, vec3};
use rodio::buffer::SamplesBuffer;
use rodio::stream::MixerDeviceSink;
use rodio::{Decoder, DeviceSinkBuilder, Source, SpatialPlayer};
use rustcraft::player::Player;
use rustcraft::simulation::BlockBreak;
use rustcraft::world::Block;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Cursor, Read};
use std::path::Path;
use std::time::{Duration, Instant};

const EVENTS: [&str; 10] = [
    "stone",
    "grass",
    "gravel",
    "sand",
    "wood",
    "poplar_leaves",
    "red_shrub",
    "shelf_mushroom",
    "wool",
    "glass",
];
const MAX_VOICES: usize = 16;
const MAX_CLIP_SAMPLES: usize = 192_000;
const MAX_CLIP_BYTES: u64 = 128 * 1024;

fn event(block: Block) -> Option<&'static str> {
    Some(match block.item() {
        Block::Grass => "grass",
        Block::Soil => "gravel",
        Block::Sand => "sand",
        Block::PoplarLog | Block::PoplarPlanks => "wood",
        Block::PoplarLeaves => "poplar_leaves",
        Block::RedShrub => "red_shrub",
        Block::ShelfMushroom => "shelf_mushroom",
        Block::Wool => "wool",
        Block::Glass | Block::Light => "glass",
        Block::Stone | Block::Cobble | Block::AmberConcrete | Block::Brick | Block::Bedrock => {
            "stone"
        }
        _ => return None,
    })
}

#[derive(Deserialize)]
struct AssetIndex {
    objects: HashMap<String, Asset>,
}

#[derive(Deserialize)]
struct Asset {
    hash: String,
    size: u64,
}

#[derive(Deserialize)]
struct SoundEvent {
    sounds: Vec<SoundDefinition>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SoundDefinition {
    Name(String),
    Adjusted {
        name: String,
        volume: f32,
        pitch: f32,
    },
}

struct Clip {
    name: String,
    samples: SamplesBuffer,
    volume: f32,
    pitch: f32,
}

struct Voice {
    player: SpatialPlayer,
    position: Vec3,
    clip_volume: f32,
    id: u64,
    reported: bool,
}

pub struct BreakAudio {
    clips: HashMap<&'static str, Vec<Clip>>,
    voices: Vec<Voice>,
    output: Option<MixerDeviceSink>,
    device_retry: Option<Instant>,
    gain: f32,
    serial: u64,
    log: bool,
}

impl BreakAudio {
    pub fn load(log: bool) -> Option<Self> {
        let Some(client) = installed_java_client() else {
            eprintln!("break_audio_unavailable: local Java 26.3 client missing");
            return None;
        };
        match Self::read_catalog(&client, log) {
            Ok(clips) if !clips.is_empty() => {
                let mut audio = Self {
                    clips,
                    voices: Vec::new(),
                    output: None,
                    device_retry: None,
                    gain: 1.,
                    serial: 0,
                    log,
                };
                audio.prepare_output();
                Some(audio)
            }
            Ok(_) => {
                eprintln!("break_audio_unavailable: no local block sound clips");
                None
            }
            Err(error) => {
                eprintln!("break_audio_unavailable: {error}");
                None
            }
        }
    }

    fn read_catalog(client: &Path, log: bool) -> io::Result<HashMap<&'static str, Vec<Clip>>> {
        // Mojang Java 26.3 version metadata specifies asset index 34.
        let assets = client
            .ancestors()
            .nth(3)
            .ok_or_else(|| io::Error::other("could not locate the Java installation"))?
            .join("assets");
        let index_file = File::open(assets.join("indexes/34.json"))?;
        let index: AssetIndex = serde_json::from_reader(index_file.take(2 * 1024 * 1024))?;
        let definition_bytes =
            read_asset(client, &index, "minecraft/sounds.json", 2 * 1024 * 1024)?;
        let definitions: serde_json::Value = serde_json::from_slice(&definition_bytes)?;
        let mut catalog = HashMap::new();
        for material in EVENTS {
            let key = format!("block.{material}.break");
            let mut clips = Vec::new();
            if let Some(event) = definitions.get(&key).and_then(|value| {
                SoundEvent::deserialize(value)
                    .inspect_err(|error| eprintln!("break_audio_invalid_event {key}: {error}"))
                    .ok()
            }) {
                for sound in event.sounds.iter().take(16) {
                    match Clip::read(client, &index, sound) {
                        Ok(clip) => clips.push(clip),
                        Err(error) => eprintln!("break_audio_clip_unavailable {key}: {error}"),
                    }
                }
            }
            if clips.is_empty() {
                eprintln!("break_audio_event_unavailable {key}");
            } else {
                if log {
                    eprintln!("break_audio_loaded event={key} variants={}", clips.len());
                }
                catalog.insert(material, clips);
            }
        }
        Ok(catalog)
    }

    fn prepare_output(&mut self) {
        if self.output.is_some() {
            return;
        }
        let now = Instant::now();
        if self.device_retry.is_some_and(|retry| retry > now) {
            return;
        }
        match DeviceSinkBuilder::open_default_sink() {
            Ok(mut output) => {
                output.log_on_drop(false);
                if self.log {
                    eprintln!("break_audio_device {:?}", output.config());
                }
                self.output = Some(output);
            }
            Err(error) => {
                self.device_retry = Some(now + Duration::from_secs(5));
                eprintln!("break_audio_output_unavailable: {error}");
            }
        }
    }

    pub fn set_gain(&mut self, gain: f32) {
        if self.gain != gain {
            self.gain = gain;
            for voice in &self.voices {
                voice.player.set_volume(voice.clip_volume * gain);
            }
        }
    }

    pub fn play(&mut self, broken: BlockBreak, listener: &Player) {
        let Some(material) = event(broken.block) else {
            return;
        };
        if self.gain == 0. {
            if self.log {
                eprintln!("break_audio_muted event=block.{material}.break");
            }
            return;
        }
        self.prepare_output();
        let Some(output) = &self.output else { return };
        let Some(clips) = self.clips.get(material) else {
            return;
        };
        if self.voices.len() == MAX_VOICES {
            self.voices.remove(0);
        }
        let clip = &clips[macroquad::rand::gen_range(0, clips.len())];
        let position = broken.point.as_vec3() + Vec3::splat(0.5);
        let source = relative_position(listener, position);
        let player =
            SpatialPlayer::connect_new(output.mixer(), source, [-0.09, 0., 0.], [0.09, 0., 0.]);
        // Level event 2001 applies 0.8 to the block sound's pitch before sample-specific pitch.
        let pitch = 0.8 * clip.pitch;
        let gain = clip.volume * self.gain;
        player.set_volume(gain);
        player.append(clip.samples.clone().speed(pitch));
        self.serial += 1;
        let id = self.serial;
        if self.log {
            eprintln!(
                "break_audio_play id={id} event=block.{material}.break sample={} pitch={pitch:.3} gain={gain:.3} point={:?}",
                clip.name,
                broken.point.to_array()
            );
        }
        self.voices.push(Voice {
            player,
            position,
            clip_volume: clip.volume,
            id,
            reported: false,
        });
    }

    pub fn update(&mut self, listener: &Player) {
        self.voices.retain_mut(|voice| {
            if self.log && !voice.reported && voice.player.get_pos() > Duration::ZERO {
                eprintln!(
                    "break_audio_rendered id={} position_ms={}",
                    voice.id,
                    voice.player.get_pos().as_millis()
                );
                voice.reported = true;
            }
            if voice.player.empty() {
                if self.log {
                    eprintln!("break_audio_finished id={}", voice.id);
                }
                return false;
            }
            voice
                .player
                .set_emitter_position(relative_position(listener, voice.position));
            true
        });
    }
}

impl Clip {
    fn read(client: &Path, index: &AssetIndex, definition: &SoundDefinition) -> io::Result<Self> {
        let (name, volume, pitch) = match definition {
            SoundDefinition::Name(name) => (name, 1., 1.),
            SoundDefinition::Adjusted {
                name,
                volume,
                pitch,
            } => (name, *volume, *pitch),
        };
        let key = format!("minecraft/sounds/{name}.ogg");
        let bytes = read_asset(client, index, &key, MAX_CLIP_BYTES)?;
        let decoder = Decoder::new_vorbis(Cursor::new(bytes)).map_err(io::Error::other)?;
        let channels = decoder.channels();
        let rate = decoder.sample_rate();
        let samples: Vec<_> = decoder.take(MAX_CLIP_SAMPLES + 1).collect();
        if samples.len() > MAX_CLIP_SAMPLES
            || !samples.iter().any(|sample| sample.abs() > f32::EPSILON)
            || !(0.0..=2.0).contains(&volume)
            || !(0.5..=2.0).contains(&pitch)
        {
            return Err(io::Error::other("invalid block sound sample"));
        }
        Ok(Self {
            name: name.clone(),
            samples: SamplesBuffer::new(channels, rate, samples),
            volume,
            pitch,
        })
    }
}

fn read_asset(client: &Path, index: &AssetIndex, key: &str, limit: u64) -> io::Result<Vec<u8>> {
    let asset = index
        .objects
        .get(key)
        .filter(|asset| {
            asset.size <= limit
                && asset.hash.len() == 40
                && asset.hash.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
        .ok_or_else(|| io::Error::other(format!("missing or invalid index entry {key}")))?;
    let path = java_object(client, &asset.hash)
        .ok_or_else(|| io::Error::other(format!("local asset missing {key}")))?;
    let mut bytes = Vec::new();
    File::open(path)?
        .take(asset.size + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 != asset.size {
        return Err(io::Error::other(format!("invalid asset length {key}")));
    }
    Ok(bytes)
}

fn relative_position(listener: &Player, position: Vec3) -> [f32; 3] {
    let offset = position - listener.eye();
    let forward = listener.direction();
    let right = forward.cross(Vec3::Y).normalize_or_zero();
    let up = right.cross(forward);
    vec3(offset.dot(right), offset.dot(up), -offset.dot(forward)).to_array()
}
