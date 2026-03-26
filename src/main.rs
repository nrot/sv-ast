use lady_deirdre::{
    lexis::SourceCode, syntax::{AbstractNode, Node, SyntaxTree}, units::Document
};

use crate::syntax::VerilogNode;

mod syntax;
mod tokens;
mod variables;

fn main() {
    let input = std::fs::read_to_string("tests/simple.v").unwrap();

    VerilogNode::debug(&input);

    let doc = Document::<VerilogNode>::new_immutable(input);

    for err in doc.errors() {
        let chars = doc.chars(&err.span);
        let text = chars.collect::<String>();
        println!("{text}: {:}", err.display(&doc));
    }
    assert!(doc.errors().next().is_none());

    for child in doc.root().children_iter() {
        match child.kind() {
            lady_deirdre::syntax::RefKind::Token => todo!(),
            lady_deirdre::syntax::RefKind::Node => {
                let nr = child.as_node_ref();
                let node = doc.get_node(&nr.entry).unwrap();
                println!("{node:#?}");
                display_module(&doc, node);
            }
        }
    }

    // for node in doc.nodes() {
    //     println!("{node:#?}")
    // }
}

fn display_module(doc: &Document<VerilogNode>, node: &VerilogNode){
    for child in node.children_iter(){
        match child.kind() {
            lady_deirdre::syntax::RefKind::Token => {
                let tk = child.as_token_ref();
                let token = doc.get_token(&tk.entry).unwrap();
            },
            lady_deirdre::syntax::RefKind::Node => {
                let nr = child.as_node_ref();
                let node = doc.get_node(&nr.entry).unwrap();
                match node {
                    VerilogNode::Assign { node: _, parent, start, left, right, end } => {
                        display_assign(doc, node);
                    },
                    VerilogNode::Declaration { node, parent, start, range, names, end } => {},
                    VerilogNode::Module { node, parent, start, name, args, entries, end } => {},
                    VerilogNode::ModuleArgs { node, parent, start, ports, end } => {},
                    VerilogNode::ModulePort { node, parent, start, dir, range, name, end } => {},
                    VerilogNode::AlwaysBlock { node, parent, start, begin, args, end } => {},
                    _ => unimplemented!()
                }
            },
        }
    }
}

fn display_assign(doc: &Document<VerilogNode>, node: &VerilogNode){
    match node {
        VerilogNode::Assign { node:_, parent, start, left, right, end } => {
            let name = doc.get_string(&left.entry).unwrap();
            println!("Assign {name} = ;");
        },
        _=> {
            unreachable!();
        }
    }
    
}