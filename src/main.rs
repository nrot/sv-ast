use lady_deirdre::{
    syntax::{AbstractNode, Node, SyntaxTree},
    units::Document,
};

use crate::syntax::VerilogNode;

mod syntax;
mod tokens;

fn main() {
    static INPUT: &'static str = r#"
    module test
    always @(clk)
    endmodule

    module test_1
    always @(clk)
    endmodule
    "#;

    VerilogNode::debug(INPUT);

    let doc = Document::<VerilogNode>::new_immutable(INPUT);

    for err in doc.errors() {
        println!("{err:?}");
    }
    assert!(doc.errors().next().is_none());

    for child in doc.root().children_iter() {
        match child.kind() {
            lady_deirdre::syntax::RefKind::Token => todo!(),
            lady_deirdre::syntax::RefKind::Node => {
                let nr = child.as_node_ref();
                let node = doc.get_node(&nr.entry).unwrap();
                println!("{node:#?}")
            }
        }
    }

    // for node in doc.nodes() {
    //     println!("{node:#?}")
    // }
}
