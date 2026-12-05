use std::collections::BTreeMap;
use std::io::{self, Read};

pub const WIDTH: u32 = 768;
pub const HEIGHT: u32 = 512;

pub type ChunkKey = (i32, i32, u32);
pub type ChunkMeshes = BTreeMap<ChunkKey, Vec<Mesh>>;

pub const PHASES: [(&str, Option<u32>); 7] = [
    ("empty", None),
    ("load", Some(0)),
    ("reuse", None),
    ("edit", Some(1)),
    ("unload", None),
    ("revisit", Some(0)),
    ("shutdown", None),
];

pub fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}

pub struct Mesh {
    pub blend: bool,
    pub vertices: Vec<u8>,
    pub indices: Vec<u8>,
}

fn integer(input: &mut impl Read) -> io::Result<u32> {
    let mut bytes = [0; 4];
    input.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

pub fn load_meshes(path: &std::path::Path) -> io::Result<ChunkMeshes> {
    let mut input = io::BufReader::new(std::fs::File::open(path)?);
    let mut signature = [0; 8];
    input.read_exact(&mut signature)?;
    if &signature != b"RCMESH01" {
        return Err(io::Error::other("invalid mesh fixture header"));
    }
    let mut chunks = BTreeMap::new();
    for _ in 0..16 {
        let key = (
            integer(&mut input)? as i32,
            integer(&mut input)? as i32,
            integer(&mut input)?,
        );
        let count = integer(&mut input)?;
        if !(1..=24).contains(&count) || key.2 > 1 || chunks.contains_key(&key) {
            return Err(io::Error::other("invalid mesh fixture column"));
        }
        let mut meshes = Vec::new();
        for _ in 0..count {
            let blend = integer(&mut input)? != 0;
            let vertices = integer(&mut input)? as usize;
            let indices = integer(&mut input)? as usize;
            if !(4..=8000).contains(&vertices) || vertices % 4 != 0 || indices != vertices / 4 * 6 {
                return Err(io::Error::other("invalid mesh lengths"));
            }
            let mut vertex_data = vec![0; vertices * 16];
            let mut index_data = vec![0; indices * 2];
            input.read_exact(&mut vertex_data)?;
            input.read_exact(&mut index_data)?;
            if index_data
                .chunks_exact(2)
                .any(|pair| usize::from(u16::from_le_bytes([pair[0], pair[1]])) >= vertices)
            {
                return Err(io::Error::other("fixture index outside vertex array"));
            }
            meshes.push(Mesh {
                blend,
                vertices: vertex_data,
                indices: index_data,
            });
        }
        chunks.insert(key, meshes);
    }
    if input.read(&mut [0])? != 0 {
        return Err(io::Error::other("unexpected data after mesh fixture"));
    }
    Ok(chunks)
}
