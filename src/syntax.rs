use lady_deirdre::{
    lexis::TokenRef,
    syntax::{Node, NodeRef},
};

use crate::tokens::VerilogToken;

#[derive(Node, Debug)]
#[token(VerilogToken)]
#[trivia($Whitespace)]
#[define(ROOT_BODY = Module | Assign | Declaration)]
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

    #[rule(start:$Assign left:$Literal $Eq (right: $Literal | $And | $Or)* end: $SemiColon)]
    #[denote(ASSIGN)]
    Assign {
        #[node]
        node: NodeRef,
        #[parent]
        parent: NodeRef,
        #[child]
        start: TokenRef,
        #[child]
        left: TokenRef,
        #[child]
        right: Vec<TokenRef>,
        #[child]
        end: TokenRef,
    },

    #[rule(start:($Register | $Wire) range:Range? (names: $Literal)*{$Comma} end:$SemiColon)]
    #[denote(DECLARATION)]
    Declaration{
        #[node]
        node: NodeRef,
        #[parent]
        parent: NodeRef,
        #[child]
        start: TokenRef,
        #[child]
        range: NodeRef,
        #[child]
        names: Vec<TokenRef>,
        #[child]
        end: TokenRef,
    },

    #[rule($BraceOpen start_size: $Number? $Colon end_size: $Number? $BraceClose)]
    Range{
        #[node]
        node: NodeRef,
        #[parent]
        parent: NodeRef,
        #[child]
        start_size: TokenRef,
        #[child]
        end_size: TokenRef
    },

    #[rule(start:$Module name:$Literal (entries: MODULEBODY)* end: $EndModule)]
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

    #[rule(start:$Dog $ArgOpen ( clocks: $Literal)+ end:$ArgClose)]
    #[denote(ALWAYS_ARGS)]
    AlwaysArgs{
        #[node]
        node: NodeRef,
        #[parent]
        parent: NodeRef,
        #[child]
        start: TokenRef,
        #[child]
        end: TokenRef,
    }
}
