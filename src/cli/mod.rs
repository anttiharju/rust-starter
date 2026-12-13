use clap::command;

mod style;
use style::get_style;

pub fn parse_args() {
    command!()
        .version(concat!(env!("CARGO_PKG_VERSION"), " built on ", env!("BUILD_TIME")))
        .styles(get_style())
        .get_matches();
}
