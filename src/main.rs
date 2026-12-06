#![feature(gen_blocks)]
#![allow(unused)]
mod agent;
mod agentgraph;
mod draw;
mod environment;
mod lake;
mod matrix;
use crate::agent::QIterAgent;
use crate::agentgraph::svg::{render_svg, save_svg};
//use crate::dot::DotRenderer;
use crate::draw::draw_figure;
use crate::environment::StepResult;
use crate::matrix::Matrix;
use environment::Environment;
use macroquad::prelude::*;

use anyhow::Result;
use draw::draw_grid;
use lake::Lake;
use lake::dot::LakeGraphRenderer;
use ordered_float::NotNan;

const X: bool = true;
const O: bool = false;

async fn display_loop(lake: &mut Lake) -> bool {
    lake.reset();
    loop {
        clear_background(BLUE);
        draw_grid(lake.map());
        draw_figure(lake.map(), lake.player_pos());

        let StepResult {
            reward,
            terminated,
            truncated,
            ..
        } = lake.step(lake.sample());

        if truncated {
            return false;
        }

        if terminated {
            lake.reset();
        }

        if reward == 1.0 {
            return true;
        }

        std::thread::sleep(std::time::Duration::from_millis(500));

        next_frame().await
    }
}

#[macroquad::main("MyGame")]
async fn main() -> Result<()> {
    #[rustfmt::skip]
    let map: Vec<bool> = vec![
        O, O, O, O,
        O, X, O, X, 
        O, O, O, X, 
        X, O, O, O
        ];

    let map: Matrix<bool> = Matrix::from_vec(map, 4, 4)?;

    let lake_factory = move || Lake::new(map.clone(), 200).expect("invalid lake ??");

    let mut agent = QIterAgent::new(lake_factory, NotNan::new(0.9).unwrap());
    agent.play_random(100);

    agent.value_iteration();

    let dot = save_svg(&agent.agent_graph(), "random_play.dot");

    let renderer = LakeGraphRenderer::new()?;
    let lake_dot = renderer.render_dot(agent.agent_graph());
    println!("{lake_dot}");
    render_svg(&lake_dot, "my_lake.dot");

    //display_loop(&mut lake).await;
    Ok(())
}
