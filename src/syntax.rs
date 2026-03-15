use lady_deirdre::{
    lexis::TokenRef,
    syntax::{Node, NodeRef},
};

use crate::tokens::VerilogToken;

#[derive(Node, Debug)]
#[token(VerilogToken)]
#[trivia($Whitespace)]
#[define(ROOT_BODY = Module)]
#[define(MODULEBODY =  AlwaysBlock)]
pub enum VerilogNode {
    #[root]
    #[rule((childs: ROOT_BODY)*)]
    Root {
        #[node]
        node: NodeRef,
        #[parent]
        parent: NodeRef,
        #[child]
        childs: Vec<NodeRef>,
    },

    #[rule(start: $Module name:$Literal (entries: MODULEBODY)* end: $EndModule)]
    // #[denote(MODULE)]
    #[recovery()]
    Module {
        #[node]
        node: NodeRef,
        #[parent]
        parent: NodeRef,
        #[child]
        start: TokenRef,
        #[child]
        name: TokenRef,
        #[child]
        entries: Vec<NodeRef>,
        #[child]
        end: TokenRef,
    },
    #[rule(start: $Always $Dog $ArgOpen (clocks: $Literal)+ end:$ArgClose )]
    #[denote(ALWAYS_BLOCK)]
    AlwaysBlock {
        #[node]
        node: NodeRef,
        #[parent]
        parent: NodeRef,
        #[child]
        start: TokenRef,
        #[child]
        clocks: Vec<TokenRef>,
        #[child]
        end: TokenRef,
    },
}
