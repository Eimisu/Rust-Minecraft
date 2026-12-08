use super::{Block, CHUNK, Dimension, HORIZONTAL_LIMIT, World, horizontal_in_world};
use macroquad::math::{IVec3, Vec3};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const MAX_SIZE: i32 = 21;
const NEIGHBORS: [IVec3; 6] = [
    IVec3::X,
    IVec3::NEG_X,
    IVec3::Y,
    IVec3::NEG_Y,
    IVec3::Z,
    IVec3::NEG_Z,
];

impl Block {
    pub fn portal_axis(self) -> Option<IVec3> {
        match self {
            Self::PortalX => Some(IVec3::X),
            Self::PortalZ => Some(IVec3::Z),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
struct Frame {
    origin: IVec3,
    axis: IVec3,
    width: i32,
    height: i32,
}

impl Frame {
    fn cells(self) -> impl Iterator<Item = IVec3> {
        (0..self.height).flat_map(move |y| {
            (0..self.width).map(move |x| self.origin + self.axis * x + IVec3::Y * y)
        })
    }

    fn find(
        start: IVec3,
        axis: IVec3,
        get: impl Fn(IVec3) -> Block,
        interior: impl Fn(Block) -> bool,
    ) -> Option<Self> {
        let mut origin = start;
        for _ in 0..MAX_SIZE {
            if !interior(get(origin - IVec3::Y)) {
                break;
            }
            origin -= IVec3::Y;
        }
        for _ in 0..MAX_SIZE {
            let left = origin - axis;
            if !interior(get(left)) || get(left - IVec3::Y) != Block::Obsidian {
                break;
            }
            origin = left;
        }
        if get(origin - axis) != Block::Obsidian {
            return None;
        }
        let width = (0..=MAX_SIZE).find(|&x| {
            let cell = origin + axis * x;
            !interior(get(cell)) || get(cell - IVec3::Y) != Block::Obsidian
        })?;
        if width < 2 || get(origin + axis * width) != Block::Obsidian {
            return None;
        }
        for height in 0..=MAX_SIZE {
            let row = origin + IVec3::Y * height;
            if height >= 3 && (0..width).all(|x| get(row + axis * x) == Block::Obsidian) {
                let frame = Self {
                    origin,
                    axis,
                    width,
                    height,
                };
                return frame.cells().any(|cell| cell == start).then_some(frame);
            }
            if get(row - axis) != Block::Obsidian
                || get(row + axis * width) != Block::Obsidian
                || !(0..width).all(|x| interior(get(row + axis * x)))
            {
                break;
            }
        }
        None
    }
}

impl World {
    pub fn portal_destination(&mut self, feet: Vec3, axis: IVec3) -> Option<(Vec3, IVec3)> {
        let (scale, radius) = match self.dimension() {
            Dimension::Nether => (0.125, 16),
            Dimension::Overworld => (8., 128),
        };
        let mut target = (feet * Vec3::new(scale, 1., scale)).floor().as_ivec3();
        target.x = target.x.clamp(-HORIZONTAL_LIMIT, HORIZONTAL_LIMIT - 1);
        target.z = target.z.clamp(-HORIZONTAL_LIMIT, HORIZONTAL_LIMIT - 1);
        let search = |point: IVec3| {
            let delta = point - target;
            let square = |value: i32| i64::from(value).pow(2);
            (square(delta.x) + square(delta.y) + square(delta.z), point.y, point.x, point.z)
        };
        let mut closest = None;
        let columns_x = (target.x - radius).div_euclid(CHUNK)..=(target.x + radius).div_euclid(CHUNK);
        let columns_z = (target.z - radius).div_euclid(CHUNK)..=(target.z + radius).div_euclid(CHUNK);
        for cx in columns_x {
            for cz in columns_z.clone() {
                let Some(edits) = self.edits.get(&(cx, cz)) else { continue };
                for (&point, &block) in edits {
                    let Some(axis) = block.portal_axis() else { continue };
                    let cell = IVec3::from_array(point);
                    if (cell.x - target.x).abs() <= radius && (cell.z - target.z).abs() <= radius
                        && closest.is_none_or(|(best, _)| search(cell) < search(best))
                    {
                        closest = Some((cell, axis));
                    }
                }
            }
        }
        if let Some((cell, axis)) = closest {
            let get = |point: IVec3| self.get(point.to_array());
            let frame = Frame::find(cell, axis, get, |block| block.portal_axis() == Some(axis))?;
            let bottom = IVec3::new(cell.x, frame.origin.y, cell.z);
            return Some((bottom.as_vec3() + Vec3::new(0.5, 0., 0.5), axis));
        }
        let origin = self.create_destination(target, axis)?;
        let bottom = if search(origin + axis) < search(origin) { origin + axis } else { origin };
        Some((bottom.as_vec3() + Vec3::new(0.5, 0., 0.5), axis))
    }

    fn create_destination(&mut self, target: IVec3, axis: IVec3) -> Option<IVec3> {
        let normal = if axis == IVec3::X { IVec3::Z } else { IVec3::X };
        let cells = |origin: IVec3| {
            (-1..=3).flat_map(move |y| {
                (-1..=2).flat_map(move |along| {
                    (-1..=1).map(move |across| {
                        (origin + IVec3::Y * y + axis * along + normal * across, y, along, across)
                    })
                })
            })
        };
        let top = if self.dimension() == Dimension::Nether { 127 } else { self.vertical_range().end };
        let usable_y = self.vertical_range().start + 2..top - 3;
        let mut candidates: Vec<_> = (-16_i32..=16)
            .flat_map(|z| (-16_i32..=16).map(move |x| (x, z)))
            .collect();
        candidates.sort_unstable_by_key(|&(x, z)| (x * x + z * z, x, z));
        let mut site = None;
        let terrain = &self.terrain;
        for dry in [true, false] {
            site = candidates.iter().filter_map(|&(x, z)| {
                let near = target + IVec3::new(x, 0, z);
                let floor = (-1..=2).flat_map(|along| (-1..=1).map(move |across| {
                    let cell = near + axis * along + normal * across;
                    terrain.top(cell.x, cell.z)
                })).max()?;
                let origin = near.with_y((floor + 1).clamp(usable_y.start, usable_y.end - 1));
                let fits = cells(origin).all(|(point, y, _, _)| {
                    let at = point.to_array();
                    if !horizontal_in_world(point.x, point.z)
                        || self.edits.get(&(point.x.div_euclid(CHUNK), point.z.div_euclid(CHUNK)))
                            .is_some_and(|edits| edits.contains_key(&at))
                        || self.piston_is_moving(at)
                    {
                        return false;
                    }
                    let block = self.get(at);
                    if dry {
                        if y == -1 { block.opaque() && block != Block::Bedrock } else { block == Block::Air }
                    } else {
                        block != Block::Bedrock
                    }
                });
                fits.then_some(origin)
            }).next();
            if site.is_some() {
                break;
            }
        }
        let origin = site?;
        for (point, y, along, across) in cells(origin) {
            let frame = across == 0 && (y == -1 || y == 3 || along == -1 || along == 2);
            let block = if frame || y == -1 { Block::Obsidian } else { Block::Air };
            self.edit(point.to_array(), block);
        }
        self.ignite(origin, axis, &mut |_, _| {});
        (self.get(origin.to_array()).portal_axis() == Some(axis)).then_some(origin)
    }

    pub(crate) fn ignite(
        &mut self,
        point: IVec3,
        preferred_axis: IVec3,
        on_edit: &mut impl FnMut([i32; 3], Block),
    ) -> bool {
        if self.get(point.to_array()) != Block::Air {
            return false;
        }
        let other_axis = if preferred_axis == IVec3::X {
            IVec3::Z
        } else {
            IVec3::X
        };
        let frame = [preferred_axis, other_axis].into_iter().find_map(|axis| {
            Frame::find(
                point,
                axis,
                |cell| self.get(cell.to_array()),
                |block| matches!(block, Block::Air | Block::Fire),
            )
        });
        if let Some(frame) = frame {
            let block = if frame.axis == IVec3::X {
                Block::PortalX
            } else {
                Block::PortalZ
            };
            if frame.cells().any(|cell| {
                !(self.vertical_range().start + 1..self.vertical_range().end).contains(&cell.y)
                    || !horizontal_in_world(cell.x, cell.z)
                    || self.piston_is_moving(cell.to_array())
            }) {
                return false;
            }
            self.write_portal_cells(frame.cells(), block, on_edit);
            return true;
        }
        self.get((point - IVec3::Y).to_array()).opaque()
            && self
                .edit_with_events(point.to_array(), Block::Fire, on_edit)
                .is_some()
    }

    fn write_portal_cells(
        &mut self,
        cells: impl Iterator<Item = IVec3>,
        block: Block,
        on_edit: &mut impl FnMut([i32; 3], Block),
    ) {
        let changes: Vec<_> = cells
            .filter_map(|cell| {
                let point = cell.to_array();
                self.store_block(point, block)
                    .map(|previous| (point, previous))
            })
            .collect();
        for &(point, previous) in &changes {
            self.after_block_write(point, previous, block);
            on_edit(point, block);
        }
        for (point, previous) in changes {
            self.redstone_edited(point, previous, block, on_edit);
        }
    }

    pub(super) fn update_portal_after_edit(
        &mut self,
        point: [i32; 3],
        previous: Block,
        on_edit: &mut impl FnMut([i32; 3], Block),
    ) {
        let position = IVec3::from_array(point);
        let above = (position + IVec3::Y).to_array();
        if self.get(above) == Block::Fire && !self.get(point).opaque() {
            self.edit_with_events(above, Block::Air, on_edit);
        }
        if previous != Block::Obsidian && previous.portal_axis().is_none() {
            return;
        }
        let mut examined = BTreeSet::new();
        for offset in NEIGHBORS {
            let neighbor = position + offset;
            let block = self.get(neighbor.to_array());
            let Some(axis) = block.portal_axis() else {
                continue;
            };
            if examined.contains(&neighbor.to_array())
                || Frame::find(
                    neighbor,
                    axis,
                    |cell| self.get(cell.to_array()),
                    |cell| cell == block,
                )
                .is_some()
            {
                continue;
            }
            let mut queue = VecDeque::from([neighbor]);
            examined.insert(neighbor.to_array());
            let mut invalid = Vec::new();
            while let Some(cell) = queue.pop_front() {
                invalid.push(cell);
                for step in [axis, -axis, IVec3::Y, IVec3::NEG_Y] {
                    let next = cell + step;
                    if self.get(next.to_array()) == block && examined.insert(next.to_array()) {
                        queue.push_back(next);
                    }
                }
            }
            self.write_portal_cells(invalid.into_iter(), Block::Air, on_edit);
        }
    }
}

pub fn valid_portal_save(edits: &[([i32; 3], Block)]) -> bool {
    let mut pending: BTreeSet<_> = edits
        .iter()
        .filter_map(|&(point, block)| block.portal_axis().map(|_| point))
        .collect();
    if pending.is_empty() {
        return true;
    }
    let blocks: BTreeMap<_, _> = edits.iter().copied().collect();
    let get = |cell: IVec3| blocks.get(&cell.to_array()).copied().unwrap_or(Block::Air);
    while let Some(&point) = pending.first() {
        let cell = IVec3::from_array(point);
        let block = get(cell);
        let Some(frame) = block
            .portal_axis()
            .and_then(|axis| Frame::find(cell, axis, get, |next| next == block))
        else {
            return false;
        };
        for cell in frame.cells() {
            pending.remove(&cell.to_array());
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_frame(world: &mut World, origin: IVec3, axis: IVec3, width: i32, height: i32) {
        for y in -1..=height {
            for x in -1..=width {
                let side = x == -1 || x == width;
                let cap = y == -1 || y == height;
                let point = (origin + axis * x + IVec3::Y * y).to_array();
                let block = if side != cap {
                    Block::Obsidian
                } else {
                    Block::Air
                };
                if world.get(point) != block {
                    assert!(world.edit(point, block));
                }
            }
        }
    }

    #[test]
    fn portal_search_scales_signed_coordinates_and_can_reuse_an_unloaded_frame() {
        let mut nether = World::generate_dimension(42, super::super::DIAMOND_GENERATOR_VERSION, Dimension::Nether);
        let input = Vec3::new(-80.5, 54., 80.5);
        let (feet, axis) = nether.portal_destination(input, IVec3::X).unwrap();
        assert_eq!(axis, IVec3::X);
        assert!((feet.x + 11.).abs() <= 16.5);
        assert!((feet.z - 10.).abs() <= 16.5);
        assert!(nether.get((feet.floor().as_ivec3() - IVec3::Y).to_array()).opaque());
        assert_eq!(nether.get(feet.floor().as_ivec3().to_array()), Block::PortalX);
        let before = nether.edits();
        assert_eq!(nether.portal_destination(input, IVec3::Z), Some((feet, axis)));
        assert_eq!(nether.edits(), before);
    }

    #[test]
    fn portals_check_bounds_and_axes_and_collapse_across_columns() {
        let mut world = World::generate_version(42, super::super::DIAMOND_GENERATOR_VERSION);
        let mut changed = |_, _| {};
        for (origin, axis, width, height, expected) in [
            (IVec3::new(79, 70, 79), IVec3::X, 2, 3, Block::PortalX),
            (IVec3::new(79, 70, 95), IVec3::Z, 21, 21, Block::PortalZ),
            (IVec3::new(79, 70, 130), IVec3::X, 22, 3, Block::Fire),
            (IVec3::new(79, 70, 140), IVec3::X, 1, 3, Block::Fire),
            (IVec3::new(79, 70, 150), IVec3::X, 2, 22, Block::Fire),
        ] {
            build_frame(&mut world, origin, axis, width, height);
            assert!(world.ignite(origin, IVec3::X, &mut changed));
            assert_eq!(world.get(origin.to_array()), expected);
            assert!(!world.ignite(origin, axis, &mut changed));
            assert!(valid_portal_save(&world.edits()));
            if expected != Block::Fire {
                let opposite = origin + axis * (width - 1) + IVec3::Y * (height - 1);
                assert_eq!(world.get(opposite.to_array()), expected);
                let corner = (origin - axis - IVec3::Y).to_array();
                assert!(world.edit(corner, Block::Obsidian));
                assert!(world.edit(corner, Block::Air));
                assert_eq!(world.get(origin.to_array()), expected);
                let mut damaged = world.edits();
                let side = (origin - axis).to_array();
                damaged.retain(|(point, _)| *point != side);
                assert!(!valid_portal_save(&damaged));
                assert!(world.edit(side, Block::Air));
                assert_eq!(world.get(origin.to_array()), Block::Air);
                assert_eq!(world.get(opposite.to_array()), Block::Air);
            }
        }
    }
}
