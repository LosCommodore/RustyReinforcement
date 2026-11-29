use crate::{agendgraph::graph::AgendGraph, environment::Environment};
use petgraph::dot::Dot;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AgendGraphError {
    #[error("I/O error on `{path}`: {source}")]
    ReadError {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("unknown node")]
    UnknownNode,

    #[error("wrong node type")]
    WrongNodeType,

    #[error(transparent)]
    Io(#[from] io::Error),
}
type Result<T> = std::result::Result<T, AgendGraphError>;

fn to_dot<E: Environment>(agend_graph: &AgendGraph<E>) -> String {
    format!("{:?}", Dot::new(agend_graph.graph()))
}

/// Calls graphviz and thus creates the svg-file
pub fn render_svg(dot: &String, file: impl AsRef<Path>) -> Result<()> {
    let file = file.as_ref();

    std::fs::write(file, dot.clone()).map_err(|e| AgendGraphError::ReadError {
        path: file.into(),
        source: e,
    });

    let file_name = file.file_name().expect("no filename");
    let mut file_name = file_name.to_string_lossy().into_owned();
    file_name.push_str(".svg");
    let mut svg_file = PathBuf::from(file.parent().expect("no parent ?"));
    svg_file.push(file_name);

    let out = std::process::Command::new("dot")
        .args([
            "-Tpng",
            &file.to_str().expect("could not convert filename to string"),
            "-o",
            &svg_file.to_string_lossy(),
        ])
        .status()?;

    Ok(())
}

pub fn save_svg<E: Environment>(graph: &AgendGraph<E>, file: impl AsRef<Path>) -> Result<()> {
    let file = file.as_ref();
    let dot = to_dot(&graph);
    render_svg(&dot, file);
    Ok(())
}
