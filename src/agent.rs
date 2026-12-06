#![allow(unused)]
use crate::agentgraph::{AgentGraph, EdgeType, Node};
use crate::environment::{EnvNum, Environment, StepResult};
use minijinja::Value;
use num_traits::ToPrimitive;
use num_traits::{Zero, one, zero};
use ordered_float::{FloatCore, NotNan, OrderedFloat};
use petgraph::graph::{DiGraph, NodeIndex};
use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::hash::Hash;
use std::num::NonZero;

#[allow(unused)]
pub struct QIterAgent<E: Environment> {
    env_factory: Box<dyn Fn() -> E>,
    random_executor: RandomActionExecutor<E>,
    agent_graph: AgentGraph<E>,
    action_value: HashMap<(E::O, E::A), NotNan<f64>>,
    epsilon: NotNan<f64>,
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

    pub fn random_step(&mut self, graph: &mut AgentGraph<E>) {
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

impl<E> QIterAgent<E>
where
    E: Environment<R = NotNan<f64>>,
{
    pub fn new<F>(env: F, epsilon: NotNan<f64>) -> Self
    where
        F: Fn() -> E + 'static,
    {
        let e = env();
        Self {
            env_factory: Box::new(env),
            random_executor: RandomActionExecutor::new(e),
            agent_graph: AgentGraph::new(),
            action_value: HashMap::new(),
            epsilon,
        }
    }

    pub fn play_random(&mut self, nr_steps: usize) {
        for _ in 0..nr_steps {
            self.random_executor.random_step(&mut self.agent_graph);
        }
    }

    pub fn agent_graph(&self) -> &AgentGraph<E> {
        &self.agent_graph
    }

    pub fn get_best_action(&self, node: E::O) -> Option<((E::O, E::A), NotNan<f64>)> {
        let zero = E::R::zero();

        self.agent_graph
            .graph()
            .edges(Node::State(node))
            .map(|(_, d, _)| match d {
                Node::Action(a) => (a, self.action_value.get(&a).copied().unwrap_or_default()),
                Node::State(..) => unreachable!("invalid graph"),
            })
            .max_by_key(|(action, value)| *value)
    }

    /// Iterate over all action nodes and calculte the value of each action
    /// value of an action:
    /// weighted_average([reward + epsilon * best_value(destination_state)
    ///                   for each path])
    pub fn value_iteration(&mut self) {
        let g = &self.agent_graph.graph();

        for action in self.agent_graph.iter_actions() {
            let mut value_paths = Vec::new();
            for (s, d, e) in g.edges(Node::Action(action)) {
                let (EdgeType::ToState { reward }, Node::State(state)) = (&e.edge_type, d) else {
                    unreachable!("invalid graph")
                };

                let best_action = self.get_best_action(state);

                if let Some((action, value)) = best_action {
                    let value = (*reward + self.epsilon * value);
                    value_paths.push((value, e.count));
                }
            }
            let value = value_paths
                .iter()
                .fold(NotNan::new(0f64).unwrap(), |acc, x| {
                    acc + x.0 * NotNan::new(x.1 as f64).unwrap()
                });
            let sum: u64 = value_paths.iter().map(|x| x.1).sum();

            let value = if sum != 0 {
                NotNan::new(value / sum as f64).unwrap()
            } else {
                0.into()
            };
            self.action_value.insert(action, value);
        }
    }

    pub fn play_episode(&self) -> E::R {
        let mut env = (self.env_factory)();
        let obs = env.reset();

        let action = self.get_best_action(obs);
        //let step_result = env.step(action);

        todo!()
    }
}
