mod carcassonne;
mod utils;

use carcassonne::{Board, Segment, Tile};

fn main() -> Result<(), String> {
    let mut board = Board::new();

    board
        .place_tile(
            Tile::from(vec![
                (Segment::Field, vec![0, 1, 2, 3, 6, 7]),
                (Segment::City { coat_of_arms: 1 }, vec![4, 5]),
            ]),
            0,
            0,
        )
        .unwrap();

    board
        .place_tile(
            Tile::from([
                (Segment::Field, vec![4, 5, 2, 3, 6, 7]),
                (Segment::City { coat_of_arms: 1 }, vec![0, 1]),
            ]),
            1,
            0,
        )
        .unwrap();
    

    println!("{:?}", board.generate_objects()?);
    Ok(())
}
