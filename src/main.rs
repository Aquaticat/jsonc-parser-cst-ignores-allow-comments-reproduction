use jsonc_parser::cst::CstRootNode;
use jsonc_parser::{ParseOptions, parse_to_value};

fn main() {
    let options = ParseOptions { allow_comments: false, ..Default::default() };

    assert!(parse_to_value("[1] // 1", &options).is_err());

    // This assert fails.
    assert!(CstRootNode::parse("[1] // 1", &options).is_err());
}
