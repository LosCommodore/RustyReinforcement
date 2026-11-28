#![allow(unused)]
use crate::environment::{EnvNum, Environment, StepResult};
use num_traits::{Zero, one};
use petgraph::graph::{DiGraph, NodeIndex};
use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::hash::Hash;

type Counter<T> = HashMap<T, usize>;

#[allow(unused)]
pub struct QIterAgent<E: Environment> {
    random_executor: RandomActionExecutor<E>,
    transition_counters: HashMap<Transition<E>, Counter<E::O>>,
    rewards: HashMap<Route<E::O, E::A>, E::R>,
    //graph: DiGraph<Node<E>, Edge>,
}

#[derive(Debug, Hash, PartialEq, Eq, Clone)]
pub struct Route<O: EnvNum, A: Eq + Hash + Debug> {
    pub source: O,
    pub dest: O,
    pub action: A,
}

#[derive(Debug, Hash, PartialEq, Eq, Clone)]
pub struct Transition<E: Environment> {
    pub source: E::O,
    pub action: E::A,
}

//type TransitionOf<E> = Transition<<E as Environment>::O, <E as Environment>::A>;

struct RandomActionExecutor<E: Environment> {
    env: E,
    state: E::O,
    current_node: NodeIndex,
}

/// Executes a random action on its environment infinity and resets the
/// environment always when it is finished.
impl<E: Environment> RandomActionExecutor<E> {
    /*
        fn new(mut env: E, g: &mut DiGraph<Node<E>, Edge, u32>) -> Self {
            let observation = env.reset();
            let current_node = g.add_node(Node::State(observation));
            Self {
                env,
                state: observation,
                current_node,
            }
        }
    */
    /*
       pub fn random_step(&mut self, graph: &mut DiGraph<Node<E>, Edge>) -> (Route<E::O, E::A>, E::R) {
           let action = self.env.sample();

           let StepResult {
               observation,
               reward,
               terminated,
               truncated,
           } = self.env.step(action.clone());

           // - Action node
           let n_action = graph
               .neighbors(self.current_node)
               .find(|n| {
                   let &Node::Action { action: a, .. } = &graph[*n] else {
                       unreachable!("State node must only be connected to Action nodes")
                   };
                   a == action
               })
               .unwrap_or_else(|| {
                   let action_node = Node::Action {
                       action,
                       value: E::R::zero(),
                   };
                   let new_node = graph.add_node(action_node);
                   graph.add_edge(self.current_node, new_node, Edge { count: 1 });
                   new_node
               });

           // Next State node
           let n_state_next = graph.neighbors(n_action).find(|n| match &graph[*n] {
               Node::State(o) => *o == observation,
               _ => unreachable!("Action node must only be connected to State nodes"),
           }).unwrap_or_else(|| graph.add_node(Node::State(observation)));

    */
}

impl<E: Environment> Iterator for RandomActionExecutor<E> {
    type Item = (Route<E::O, E::A>, E::R);

    fn next(&mut self) -> Option<Self::Item> {
        //Some(self.random_step())
        todo!()
    }
}

impl<E: Environment> QIterAgent<E> {
    pub fn new(env: &E) -> Self {
        /*
        Self {
            random_executor: RandomActionExecutor::new(env.clone()),
            transition_counters: HashMap::new(),
            rewards: HashMap::new(),
            graph: DiGraph::new(),
        }
        */
        todo!()
    }

    pub(crate) fn rewards(&self) -> &HashMap<Route<E::O, E::A>, E::R> {
        &self.rewards
    }

    pub fn play_random(&mut self, nr_steps: usize) {
        /*
        for _ in 0..nr_steps {
            let (route, reward) = self.random_executor.random_step();
            let transition = Transition {
                source: route.source,
                action: route.action,
            };

            self.rewards.insert(route.clone(), reward);
            *self
                .transition_counters
                .entry(transition)
                .or_default()
                .entry(route.dest)
                .or_default() += 1;
        }
        */
        todo!()
    }
}
