use quest_helper::{init_adventofcode_client, setup_info};

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;

mod day10;
mod day11;
mod day12;

fn main() {
    quest_helper::run(
        init_adventofcode_client!(),
        "2026",
        setup_info!("./day_template.rs"),
    );
}
