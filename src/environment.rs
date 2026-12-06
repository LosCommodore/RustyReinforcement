#![allow(unused)]
use num_traits::{Num, ToPrimitive};
use std::{fmt::Debug, fmt::Display, hash::Hash};

pub trait EnvNum: Num + Copy + Hash + Eq + Display + Debug + Ord + ToPrimitive {}
impl<T: Num + Copy + Hash + Eq + Display + Debug + Ord + ToPrimitive> EnvNum for T {}

pub struct StepResult<E: Environment + ?Sized> {
    pub observation: E::O,
    pub reward: E::R,
    pub terminated: bool,
    pub truncated: bool,
}

pub trait Environment: Clone + Debug {
    type A: Copy + Hash + Eq + Debug + Ord; // Action
    type O: EnvNum; // Observation
    type R: EnvNum; // Reward

    fn reset(&mut self) -> Self::O;
    fn step(&mut self, action: Self::A) -> StepResult<Self>;
    fn sample(&self) -> Self::A;
}
