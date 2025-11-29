use crate::utils::UnionFind;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub enum Segment {
    Road,
    City { coat_of_arms: u32 },
    Field,
    River,
}

impl Segment {
    pub fn is_same_variant(&self, other: &Segment) -> bool {
        match (self, other) {
            (Segment::Road, Segment::Road) => true,
            (Segment::City { .. }, Segment::City { .. }) => true,
            (Segment::Field, Segment::Field) => true,
            (Segment::River, Segment::River) => true,
            _ => false,
        }
    }

    pub fn merge(&mut self, other: &Segment) -> Result<(), String> {
        match (self, other) {
            (Segment::Road, Segment::Road) => Ok(()),
            (
                Segment::City { coat_of_arms },
                Segment::City {
                    coat_of_arms: other_coat_of_arms,
                },
            ) => {
                *coat_of_arms += other_coat_of_arms;
                Ok(())
            }
            (Segment::Field, Segment::Field) => Ok(()),
            (Segment::River, Segment::River) => Ok(()),
            (s, o) => Err(format!("Segment mismatch: {:?} and {:?}", s, o)),
        }
    }
}

#[derive(Debug)]
pub struct Object {
    size: u32,
    segment_positions: HashSet<(u32, u32)>,
    variant: Segment,
}

impl Object {
    pub fn from_segments<'a, I>(segments: I) -> Option<Self>
    where
        I: Iterator<Item = (&'a Segment, (u32, u32))>,
    {
        // Get the first segment
        let mut iter = segments.peekable();
        let (first_segment, first_position) = match iter.next() {
            Some(v) => v,
            None => return None,
        };

        let mut obj = Object::from_segment(&first_segment, first_position);

        for (segment, position) in iter {
            if let Err(e) = obj.add_segment(&segment, position) {
                println!("Error adding segment: {:?}, {}", (segment, position), e);
                return None;
            }
        }
        Some(obj)
    }

    fn from_segment(segment: &Segment, position: (u32, u32)) -> Self {
        Self {
            size: 1,
            segment_positions: HashSet::from([position]),
            variant: segment.clone(),
        }
    }

    fn add_segment(&mut self, segment: &Segment, position: (u32, u32)) -> Result<(), String> {
        if self.segment_positions.contains(&position) {
            return Ok(());
        }
        self.size += 1;
        self.segment_positions.insert(position);
        self.variant.merge(segment)?;
        Ok(())
    }
}

/// Tiles are partitioned into 8 segments according to the following diagram:
///
///    0   1
/// 7        2
/// 6        3
///    5   4
/// (Segment, Positions)
pub type Tile = Vec<(Segment, Vec<u8>)>;

pub struct Board {
    tile_arrangement: [[Option<Tile>; 5]; 5],
    groups: UnionFind<(u32, u32, u8)>,
}

impl Board {
    pub fn new() -> Self {
        Self {
            tile_arrangement: std::array::from_fn(|_| std::array::from_fn(|_| None)),
            groups: UnionFind::new(),
        }
    }

    fn get_segment_at(&self, x: u32, y: u32, z: u8) -> Option<&Segment> {
        self.tile_arrangement[x as usize][y as usize]
            .as_ref()
            .and_then(|tile| {
                tile.iter()
                    .find(|(_, positions)| positions.contains(&z))
                    .map(|(seg, _)| seg)
            })
    }

    fn connect(&mut self, a: (u32, u32, u8), b: (u32, u32, u8)) {
        self.groups.union(&a, &b);
    }

    pub fn place_tile(&mut self, tile: Tile, x: u32, y: u32) -> Result<(), String> {
        // Try to connect with adjacent tiles (0-5, 1-4 etc.).
        // Only segments of the same variant can be connected. If there is a mismatch, return None.

        // Neighbor directions and their corresponding segment pairs (on the adjacent tiles)
        let neighbors = [
            (-1, 0, 0u8, 5u8), // up:    our 0 <-> north 5
            (0, 1, 1u8, 4u8),  // right: our 1 <-> east 4
            (1, 0, 4u8, 1u8),  // down:  our 4 <-> south 1
            (0, -1, 5u8, 0u8), // left:  our 5 <-> west 0
        ];

        let mut pairs_to_connect: Vec<((u32, u32, u8), (u32, u32, u8))> = Vec::new();
        for &(dx, dy, our_pos, their_pos) in &neighbors {
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if nx < 0
                || nx >= self.tile_arrangement.len() as i32
                || ny < 0
                || ny >= self.tile_arrangement[0].len() as i32
            {
                continue;
            }
            if let Some(ref neighbor_tile) = self.tile_arrangement[nx as usize][ny as usize] {
                // Find in this tile which segment covers our_pos
                let our_seg_opt = tile
                    .iter()
                    .find(|(_, positions)| positions.contains(&our_pos))
                    .map(|(seg, _)| seg);
                // Find in neighbor tile which segment covers their_pos
                let their_seg_opt = neighbor_tile
                    .iter()
                    .find(|(_, positions)| positions.contains(&their_pos))
                    .map(|(seg, _)| seg);

                if let (Some(our_seg), Some(their_seg)) = (our_seg_opt, their_seg_opt) {
                    if !our_seg.is_same_variant(their_seg) {
                        return Err(format!("Segment mismatch at ({}, {})", x, y));
                    }
                    pairs_to_connect.push(((x, y, our_pos), (nx as u32, ny as u32, their_pos)));
                } else {
                    return Err(format!("Segment missing at ({}, {})", x, y));
                }
            }
        }

        for i in 0..8 {
            self.groups.make_set((x, y, i as u8));
        }

        for pair in pairs_to_connect {
            self.connect(pair.0, pair.1);
        }

        for (_, positions) in &tile {
            for i in 0..positions.len() {
                for j in i + 1..positions.len() {
                    let pos_i = positions[i];
                    let pos_j = positions[j];
                    self.connect((x, y, pos_i), (x, y, pos_j));
                }
            }
        }

        self.tile_arrangement[x as usize][y as usize] = Some(tile);
        Ok(())
    }

    pub fn generate_objects(&self) -> Result<Vec<Object>, String> {
        let mut objects = Vec::new();

        for group in self.groups.sets() {
            let object = Object::from_segments(group.iter().map(|pos| {
                (
                    self.get_segment_at(pos.0, pos.1, pos.2).unwrap(),
                    (pos.0, pos.1),
                )
            }));
            if let Some(object) = object {
                objects.push(object);
            }
        }

        Ok(objects)
    }
}
