#![allow(unused)]

use std::io;
use std::path::{Path, PathBuf};

use crate::environment::Environment;
use educe::Educe;
use num_traits::{Zero, zero};
use petgraph::dot::{Config, Dot};
use petgraph::graphmap::DiGraphMap;
use petgraph::visit::EdgeRef;
use thiserror::Error;

#[derive(Error, Debug)]
enum AgendGraphError {
    #[error("I/O error on `{path}`: {source}")]
    ReadError {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("unknown node")]
    UnknownNode,

    #[error("wrong node type")]
    WrongNodeType,

    #[error(transparent)]
    Io(#[from] io::Error),
}

type Result<T> = std::result::Result<T, AgendGraphError>;

#[derive(Educe)]
#[educe(Debug, Clone, PartialEq, Eq, Copy, Hash, Ord, PartialOrd)]
enum Node<E: Environment> {
    Action((E::O, E::A)),
    State(E::O),
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
enum EdgeType<E: Environment> {
    ToAction { value: E::R },
    ToState { reward: E::R },
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
struct Edge<E: Environment> {
    count: usize,
    edge_type: EdgeType<E>,
}

type EnvGraph<E> = DiGraphMap<Node<E>, Edge<E>>;

#[derive(Debug)]
struct AgendGraph<E: Environment> {
    g: EnvGraph<E>,
}

impl<E: Environment> AgendGraph<E> {
    pub fn new(inital_state: E::O) -> Self {
        let mut g = EnvGraph::<E>::new();
        Self { g }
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
                edge_type: EdgeType::ToAction { value: zero() },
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

    fn to_dot(&self) -> String {
        format!("{:?}", Dot::new(&self.g))
    }

    fn to_svg(&self, file: impl AsRef<Path>) -> Result<()> {
        let file = file.as_ref();

        let dot = self.to_dot();
        std::fs::write(file, dot).map_err(|e| AgendGraphError::ReadError {
            path: file.into(),
            source: e,
        });

        let file_name = file.file_name().expect("no filename");
        let mut file_name = file_name.to_string_lossy().into_owned();
        file_name.push_str(".svg");
        let mut svg_file = PathBuf::from(file.parent().expect("no parent ?"));
        svg_file.push(file_name);

        let out = std::process::Command::new("dot")
            .args([
                "-Tpng",
                &file.to_str().expect("could not convert filename to string"),
                "-o",
                &svg_file.to_string_lossy(),
            ])
            .status()?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::environment::StepResult;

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
        let mut g = AgendGraph::<DemoEnv>::new(9);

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
        let dot = g.to_svg("my_svg.dot");
        Ok(())
    }
}
