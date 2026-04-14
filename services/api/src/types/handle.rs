pub struct Handler<H: HandlerState> {
    state: H,
}

pub trait HandlerState {}

pub struct Query {
    source: Source,
}

pub enum Source {
    Crates(String),
    Github(String),
}

pub trait QuerySource {
    fn query() {}
}
