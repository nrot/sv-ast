use lady_deirdre::{
    lexis::{Token, TokenRef},
    syntax::{Node, NodeRef},
};

use crate::tokens::VerilogToken;

#[derive(Node, Debug)]
#[token(VerilogToken)]
#[trivia($Whitespace)]
#[define(ROOT_BODY = Module)]
#[define(MODULEBODY =  AlwaysBlock | Assign | Declaration)]
#[recovery($EndModule, $End, [$Begin..$End], [$Module..$EndModule])]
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
    Declaration {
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

    #[rule(start: $BracketOpen start_size: $Number? $Colon end_size: $Number? end: $BracketClose)]
    Range {
        #[node]
        node: NodeRef,
        #[parent]
        parent: NodeRef,
        #[child]
        start_size: TokenRef,
        #[child]
        end_size: TokenRef,
        #[child]
        start: TokenRef,
        #[child]
        end: TokenRef,
    },

    #[rule(start:$Module name:$Literal args: ModuleArgs (entries: MODULEBODY)* end: $EndModule)]
    // #[denote(MODULE)]
    #[recovery(
        [$Module..$EndModule]
    )]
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
        args: NodeRef,
        #[child]
        entries: Vec<NodeRef>,
        #[child]
        end: TokenRef,
    },

    #[rule(start: $ArgOpen (ports: ModulePort )*  end: $ArgClose)]
    #[denote(MODULE_ARGS)]
    ModuleArgs {
        #[node]
        node: NodeRef,
        #[parent]
        parent: NodeRef,
        #[child]
        start: TokenRef,
        #[child]
        ports: Vec<NodeRef>,
        #[child]
        end: TokenRef,
    },

    #[rule(dir: ($Input | $Output)? start:($Register | $Wire)? range:Range? name: $Literal end:$Comma?)]
    #[denote(MODULE_PORT)]
    ModulePort {
        #[node]
        node: NodeRef,
        #[parent]
        parent: NodeRef,
        #[child]
        start: TokenRef,
        #[child]
        dir: TokenRef,
        #[child]
        range: NodeRef,
        #[child]
        name: TokenRef,
        #[child]
        end: TokenRef,
    },

    #[rule(start: $Always args:AlwaysArgs begin:$Begin end:$End )]
    #[recovery(
        [$Begin..$End],
    )]
    #[denote(ALWAYS_BLOCK)]
    AlwaysBlock {
        #[node]
        node: NodeRef,
        #[parent]
        parent: NodeRef,
        #[child]
        start: TokenRef,
        #[child]
        begin: TokenRef,
        #[child]
        args: NodeRef,
        #[child]
        end: TokenRef,
    },

    #[rule(start:$Dog $ArgOpen (edges: ($Posedge | $Negedge)? clocks: $Literal delimeter: ($Or | $And)? )+ end:$ArgClose)]
    #[denote(ALWAYS_ARGS)]
    AlwaysArgs {
        #[node]
        node: NodeRef,
        #[parent]
        parent: NodeRef,
        #[child]
        start: TokenRef,
        #[child]
        edges: Vec<TokenRef>,
        #[child]
        clocks: Vec<TokenRef>,
        #[child]
        delimeter: Vec<TokenRef>,
        #[child]
        end: TokenRef,
    },
}
