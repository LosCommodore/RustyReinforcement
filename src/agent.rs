#![allow(unused)]
use crate::agendgraph::AgendGraph;
use crate::environment::{EnvNum, Environment, StepResult};
use num_traits::{Zero, one};
use petgraph::graph::{DiGraph, NodeIndex};
use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::hash::Hash;

#[allow(unused)]
pub struct QIterAgent<E: Environment> {
    random_executor: RandomActionExecutor<E>,
    graph: AgendGraph<E>,
}

struct RandomActionExecutor<E: Environment> {
    env: E,
    state: E::O,
}

/// Executes a random action on its environment infinity and resets the
/// environment always when it is finished.
impl<E: Environment> RandomActionExecutor<E> {
    fn new(mut env: E) -> Self {
        let observation = env.reset();
        Self {
            env,
            state: observation,
        }
    }

    pub fn random_step(&mut self, graph: &mut AgendGraph<E>) {
        let action = self.env.sample();

        let StepResult {
            observation,
            reward,
            terminated,
            truncated,
        } = self.env.step(action.clone());

        if terminated || truncated {
            self.state = self.env.reset();
        } else {
            graph.add_step(self.state, action, observation, reward);
            self.state = observation;
        }
    }
}

impl<E: Environment> QIterAgent<E> {
    pub fn new(env: &E) -> Self {
        Self {
            random_executor: RandomActionExecutor::new(env.clone()),
            graph: AgendGraph::new(),
        }
    }

    pub fn play_random(&mut self, nr_steps: usize) {
        for _ in 0..nr_steps {
            self.random_executor.random_step(&mut self.graph);
        }
    }

    pub fn graph(&self) -> &AgendGraph<E> {
        &self.graph
    }
}
