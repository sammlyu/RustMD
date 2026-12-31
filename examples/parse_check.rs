//! Diagnostic: parse the exact heading lines from the user's document.
use comrak::{Arena, parse_document, Options};

fn dump<'a>(node: &'a comrak::nodes::AstNode<'a>, depth: usize) {
    let data = node.data.borrow();
    println!("{:indent$}{:?}", "", format!("{:?}", data.value), indent = depth * 2);
    for child in node.children() {
        dump(child, depth + 1);
    }
}

fn main() {
    // Exact cases from the user's screenshot:
    //   # ***Test***   (no spaces around the word)
    //   # My **bold** title  (spaces present)
    let cases = [
        "# ***Test***",
        "# My **bold** title",
        "# **Test**",
        "# ***Bold italic***",
    ];
    for case in cases {
        println!("\n=== INPUT: {case:?} ===");
        let mut opts = Options::default();
        opts.extension.strikethrough = true;
        let arena = Arena::new();
        let tree = parse_document(&arena, case, &opts);
        dump(tree, 0);
    }
}
