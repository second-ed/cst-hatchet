use libcst_native::{CompoundStatement, Expression, Statement, parse_module};
use std::{env, fs, path::PathBuf};

fn main() {
    let path = PathBuf::from(repo_root()).join("python/file.py");

    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(_) => panic!(),
    };

    let tree = parse_module(&source, None);

    let binding = tree.unwrap();

    let node = match &binding.body[0] {
        Statement::Compound(node) => match node {
            CompoundStatement::FunctionDef(func_def) => Some(func_def),
            _ => None,
        },
        Statement::Simple(_) => None,
    };

    let _ = dbg!(&node.unwrap().name.value);
}

fn repo_root() -> String {
    env::var("CARGO_MANIFEST_DIR").unwrap()
}
