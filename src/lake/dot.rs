#![allow(unused)]

use std::fmt::Display;

use crate::{
    agendgraph::{AgendGraph, Node},
    agent::QIterAgent,
    environment::Environment,
    lake::{Direction, Lake},
};
use anyhow::{Context, Result};
use minijinja::context;

const TEMPLATE_NAME: &str = "graph_dot.j2";

pub struct LakeGraphRenderer {
    env: minijinja::Environment<'static>,
}

impl From<Direction> for minijinja::Value {
    fn from(value: Direction) -> Self {
        match value {
            Direction::Down => "▼".into(),
            Direction::Up => "▲".into(),
            Direction::Left => "◀".into(),
            Direction::Right => "▶".into(),
        }
    }
}

impl LakeGraphRenderer {
    pub fn new() -> Result<Self> {
        let mut env = minijinja::Environment::new();

        env.add_template(TEMPLATE_NAME, include_str!("../../templates/graph.dot.j2"))
            .context("template not found")?;

        Ok(Self { env })
    }

    pub fn render_dot(&self, agent_graph: &AgendGraph<Lake>) -> String {
        let g = agent_graph.graph();

        let nodes: Vec<_> = g
            .nodes()
            .map(|n| match n {
                Node::Action((from, action)) => {
                    context! {node_id => (from, action), shape => "circle", label => action}
                }
                Node::State(s) => context! { node_id => s, shape => "square", label => s},
            })
            .collect();

        let edges: Vec<_> = g
            .all_edges()
            .map(|(from, to, e)| match ((from, to)) {
                (Node::Action(a), Node::State(s)) => {
                    context! {from => a, to => s, label=> e.count}
                }
                (Node::State(s), Node::Action(a)) => {
                    context! {from => s, to => a,  label=> e.count, color => "red"}
                }
                _ => unreachable!("invalid graph"),
            })
            .collect();

        let template = self.env.get_template(TEMPLATE_NAME).unwrap();
        template.render(context! { nodes, edges }).unwrap()
    }
}
