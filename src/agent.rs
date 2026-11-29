#![allow(unused)]
use crate::agendgraph::{AgendGraph, Node};
use crate::environment::{EnvNum, Environment, StepResult};
use minijinja::Value;
use num_traits::{Zero, one, zero};
use petgraph::graph::{DiGraph, NodeIndex};
use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::hash::Hash;

#[allow(unused)]
pub struct QIterAgent<E: Environment> {
    random_executor: RandomActionExecutor<E>,
    agent_graph: AgendGraph<E>,
    action_value: HashMap<(E::O, E::A), E::R>,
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
            agent_graph: AgendGraph::new(),
            action_value: HashMap::new(),
        }
    }

    pub fn play_random(&mut self, nr_steps: usize) {
        for _ in 0..nr_steps {
            self.random_executor.random_step(&mut self.agent_graph);
        }
    }

    pub fn agend_graph(&self) -> &AgendGraph<E> {
        &self.agent_graph
    }

    pub fn get_best_action(&self, node: E::O) -> Option<E::A> {
        let zero = E::R::zero();

        self.agent_graph
            .graph()
            .edges(Node::State(node))
            .map(|(_, d, _)| match d {
                Node::Action(a) => a,
                Node::State(..) => unreachable!("invalid graph"),
            })
            .max_by_key(|a| self.action_value.get(a).unwrap_or(&zero))
            .map(|a| a.1)
    }

    pub fn value_iteration(&self) {
        let g = self.agend_graph().graph();

        let states = g.nodes().filter(|n| matches!(n, Node::State(..)));

        //states.into_iter().map(|s| g.edges(s)).map(|(s,d,e)| ));
        todo!()
    }
}
