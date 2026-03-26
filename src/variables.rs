use std::{collections::HashSet, hash::Hash, ops::RangeInclusive};

pub enum VarState{
    Unimplemented,
    Undefined,
    Uninetialized,
    Normal,
}

pub enum Direction{
    InOut,
    Input,
    Output,
    Unknown
}

pub struct  Var{
    pub dir: Direction,
    pub tp: String,
    pub size: RangeInclusive<usize>,
    pub parent: String,
    pub name: String,
    pub state: VarState,
    pub clock_domain: String
}

impl Hash for Var{
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.parent.hash(state);
        self.name.hash(state);
    }
}

#[derive(Default)]
pub struct Ast{
    vars: HashSet<Var>
}

impl Ast{
    fn insert_var(var: Var){
        
    }
}