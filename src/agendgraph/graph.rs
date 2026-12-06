use crate::environment::Environment;
use educe::Educe;
use num_traits::{Zero, zero};
use petgraph::dot::{Config, Dot};
use petgraph::graphmap::DiGraphMap;
use petgraph::visit::EdgeRef;
use std::io;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Educe)]
#[educe(Debug, Clone, PartialEq, Eq, Copy, Hash, Ord, PartialOrd)]
pub enum Node<E: Environment> {
    Action((E::O, E::A)),
    State(E::O),
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
pub enum EdgeType<E: Environment> {
    ToAction,
    ToState { reward: E::R },
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
pub struct Edge<E: Environment> {
    pub count: usize,
    pub edge_type: EdgeType<E>,
}

type EnvGraph<E> = DiGraphMap<Node<E>, Edge<E>>;

#[derive(Debug)]
pub struct AgendGraph<E: Environment> {
    g: EnvGraph<E>,
}

impl<E: Environment> AgendGraph<E> {
    pub fn new() -> Self {
        let mut g = EnvGraph::<E>::new();
        Self { g }
    }

    pub fn graph(&self) -> &EnvGraph<E> {
        &self.g
    }

    pub fn iter_actions(&self) -> impl Iterator<Item = (E::O, E::A)> {
        self.graph().nodes().filter_map(|x| match x {
            Node::Action(a) => Some(a),
            Node::State(_) => None,
        })
    }

    pub fn add_step(&mut self, origin: E::O, action: E::A, observation: E::O, reward: E::R) {
        let action_node_idx = self.action_edge_and_node(origin, action, observation);
        self.state_edge_and_node((origin, action), observation, reward);
    }

    fn action_edge_and_node(&mut self, origin: E::O, action: E::A, destination: E::O) {
        let edge = (Node::State(origin), Node::Action((origin, action)));

        if let Some(w) = self.g.edge_weight_mut(edge.0, edge.1) {
            w.count += 1;
        } else {
            let w = Edge {
                count: 1,
                edge_type: EdgeType::ToAction,
            };
            self.g.add_edge(edge.0, edge.1, w);
        }
    }

    fn state_edge_and_node(&mut self, origin: (E::O, E::A), destination: E::O, reward: E::R) {
        let edge = (Node::Action(origin), Node::State(destination));

        if let Some(w) = self.g.edge_weight_mut(edge.0, edge.1) {
            w.count += 1;
        } else {
            let w = Edge {
                count: 1,
                edge_type: EdgeType::ToState { reward },
            };
            self.g.add_edge(edge.0, edge.1, w);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::{agendgraph::svg::save_svg, environment::StepResult};

    #[derive(Clone, Debug)]
    struct DemoEnv {
        state: usize,
    }

    impl Environment for DemoEnv {
        type A = usize;
        type O = usize;
        type R = usize;

        fn reset(&mut self) -> Self::O {
            todo!()
        }

        fn step(&mut self, action: Self::A) -> crate::environment::StepResult<Self> {
            todo!()
        }

        fn sample(&self) -> Self::A {
            todo!()
        }
    }

    #[test]
    fn test_graph() -> anyhow::Result<()> {
        let mut g = AgendGraph::<DemoEnv>::new();

        let origin = 0;
        let action = 1;
        let observation = 2;
        let reward = 3;
        g.add_step(origin, action, observation, reward);

        let origin = 0;
        let action = 1;
        let observation = 2;
        let reward = 3;
        g.add_step(origin, action, observation, reward);

        let origin = 0;
        let action = 2;
        let observation = 3;
        let reward = 3;
        g.add_step(origin, action, observation, reward);

        let origin = 0;
        let action = 1;
        let observation = 3;
        let reward = 3;
        g.add_step(origin, action, observation, reward);

        let origin = observation;
        let action = 3;
        let observation = 10;
        let reward = 4;
        g.add_step(origin, action, observation, reward);

        let origin = observation;
        let action = 1;
        let observation = 0;
        let reward = 99;
        g.add_step(origin, action, observation, reward);

        println!("{g:#?}");
        let dot = save_svg(&g, "my_svg.dot");
        Ok(())
    }
}
